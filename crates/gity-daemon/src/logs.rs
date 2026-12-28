use bincode::Options as BincodeOptions;
use gity_ipc::{bounded_bincode, LogEntry};
use serde::{Deserialize, Serialize};
use sled::Tree;
use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};
use tracing::warn;

#[derive(Clone)]
pub struct LogBook {
    inner: Arc<Mutex<HashMap<PathBuf, VecDeque<LogEntryRecord>>>>,
    capacity: usize,
    tree: Option<Tree>,
}

#[derive(Clone, Debug)]
pub struct LogEntryRecord {
    pub timestamp: SystemTime,
    pub message: String,
}

impl LogBook {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            capacity,
            tree: None,
        }
    }

    pub fn with_persistence(capacity: usize, tree: Tree) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            capacity,
            tree: Some(tree),
        }
    }

    pub fn record(&self, repo_path: &Path, message: impl Into<String>) -> LogEntry {
        let entry = LogEntryRecord {
            timestamp: SystemTime::now(),
            message: message.into(),
        };
        {
            let mut guard = self.inner.lock().expect("log book poisoned");
            let buf = guard.entry(repo_path.to_path_buf()).or_default();
            buf.push_back(entry.clone());
            if buf.len() > self.capacity {
                buf.pop_front();
            }
        }
        if let Some(tree) = &self.tree {
            let record = PersistedLogEntry::from_entry(repo_path, &entry);
            if let Ok(bytes) = bounded_bincode().serialize(&record) {
                let key = log_key(repo_path, entry.timestamp);
                if let Err(err) = tree.insert(key, bytes) {
                    warn!("failed to persist log entry: {}", err);
                }
            }
        }
        LogEntry {
            repo_path: repo_path.to_path_buf(),
            message: entry.message.clone(),
            timestamp: entry.timestamp,
        }
    }

    pub fn recent(&self, repo_path: &Path, limit: usize) -> Vec<LogEntry> {
        let guard = self.inner.lock().expect("log book poisoned");
        guard
            .get(repo_path)
            .map(|buf| {
                buf.iter()
                    .rev()
                    .take(limit)
                    .cloned()
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .map(|record| LogEntry {
                        repo_path: repo_path.to_path_buf(),
                        message: record.message,
                        timestamp: record.timestamp,
                    })
                    .collect()
            })
            .unwrap_or_else(|| {
                if let Some(tree) = &self.tree {
                    load_from_tree(tree, repo_path, limit)
                } else {
                    Vec::new()
                }
            })
    }

    /// Prune log entries older than max_age from persistent storage.
    /// Returns the number of entries pruned.
    pub fn prune_old_entries(&self, max_age: std::time::Duration) -> usize {
        let Some(tree) = &self.tree else { return 0 };

        let cutoff = SystemTime::now()
            .checked_sub(max_age)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let cutoff_nanos = cutoff
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();

        let keys_to_remove: Vec<_> = tree
            .iter()
            .filter_map(|result| result.ok())
            .filter_map(|(key, _)| {
                // Log key format: repo_path_bytes + 0x00 + timestamp_nanos_be_bytes (u128)
                // The timestamp is in the last 16 bytes of the key
                if key.len() < 17 {
                    return None; // Invalid key format
                }
                let ts_bytes: [u8; 16] = key[key.len() - 16..].try_into().ok()?;
                let timestamp_nanos = u128::from_be_bytes(ts_bytes);
                if timestamp_nanos < cutoff_nanos {
                    Some(key)
                } else {
                    None
                }
            })
            .collect();

        let mut pruned = 0;
        for key in keys_to_remove {
            if tree.remove(&key).is_ok() {
                pruned += 1;
            }
        }

        pruned
    }
}

fn log_key(repo_path: &Path, timestamp: SystemTime) -> Vec<u8> {
    let mut key = repo_path.to_string_lossy().as_bytes().to_vec();
    key.push(0);
    let ts = timestamp
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    key.extend_from_slice(&ts.to_be_bytes());
    key
}

fn load_from_tree(tree: &Tree, repo_path: &Path, limit: usize) -> Vec<LogEntry> {
    let prefix = {
        let mut p = repo_path.to_string_lossy().as_bytes().to_vec();
        p.push(0);
        p
    };
    // Enforce reasonable limits to prevent memory exhaustion
    let max_entries = limit.min(10_000);
    let mut entries: Vec<LogEntry> = tree
        .scan_prefix(&prefix)
        .filter_map(|result| {
            let (_, value) = result.ok()?;
            // Skip oversized entries
            if value.len() > MAX_LOG_ENTRY_SIZE {
                warn!("skipping oversized log entry: {} bytes", value.len());
                return None;
            }
            let record = bounded_bincode()
                .deserialize::<PersistedLogEntry>(&value)
                .ok()?;
            Some(LogEntry {
                repo_path: record.repo_path.clone(),
                message: record.message,
                timestamp: record.timestamp,
            })
        })
        .collect();
    // scan_prefix yields keys (and therefore timestamps) in ascending order,
    // so keep the newest entries while preserving oldest-first output.
    if entries.len() > max_entries {
        entries = entries.split_off(entries.len() - max_entries);
    }
    entries
}

/// Maximum allowed log entry size (1MB)
const MAX_LOG_ENTRY_SIZE: usize = 1_048_576;

#[derive(Debug, Serialize, Deserialize)]
struct PersistedLogEntry {
    repo_path: PathBuf,
    message: String,
    timestamp: SystemTime,
}

impl PersistedLogEntry {
    fn from_entry(repo_path: &Path, entry: &LogEntryRecord) -> Self {
        Self {
            repo_path: repo_path.to_path_buf(),
            message: entry.message.clone(),
            timestamp: entry.timestamp,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn temp_tree() -> sled::Tree {
        sled::Config::new()
            .temporary(true)
            .open()
            .unwrap()
            .open_tree("logs")
            .unwrap()
    }

    fn messages(entries: &[LogEntry]) -> Vec<&str> {
        entries.iter().map(|e| e.message.as_str()).collect()
    }

    #[test]
    fn recent_evicts_over_capacity_and_returns_oldest_first() {
        let book = LogBook::new(2);
        let repo = Path::new("/repo");
        book.record(repo, "one");
        book.record(repo, "two");
        book.record(repo, "three");

        assert_eq!(messages(&book.recent(repo, 10)), vec!["two", "three"]);
        assert_eq!(messages(&book.recent(repo, 1)), vec!["three"]);
    }

    #[test]
    fn recent_from_tree_matches_memory_order_after_restart() {
        let tree = temp_tree();
        let repo = Path::new("/repo");
        let book = LogBook::with_persistence(10, tree.clone());
        book.record(repo, "one");
        book.record(repo, "two");
        book.record(repo, "three");

        assert_eq!(
            messages(&book.recent(repo, 10)),
            vec!["one", "two", "three"]
        );

        let restarted = LogBook::with_persistence(10, tree);
        assert_eq!(
            messages(&restarted.recent(repo, 10)),
            vec!["one", "two", "three"]
        );
        assert_eq!(messages(&restarted.recent(repo, 2)), vec!["two", "three"]);
    }

    #[test]
    fn prefixes_for_repos_do_not_mix() {
        let tree = temp_tree();
        let repo = Path::new("/repo");
        let repo2 = Path::new("/repo2");
        let book = LogBook::with_persistence(10, tree);
        book.record(repo, "repo-one");
        book.record(repo2, "repo2-one");

        let restarted = LogBook::with_persistence(10, book.tree.clone().unwrap());
        assert_eq!(messages(&restarted.recent(repo, 10)), vec!["repo-one"]);
        assert_eq!(messages(&restarted.recent(repo2, 10)), vec!["repo2-one"]);
    }

    #[test]
    fn prune_old_entries_removes_only_old_entries() {
        let tree = temp_tree();
        let repo = Path::new("/repo");
        let old_record = PersistedLogEntry::from_entry(
            repo,
            &LogEntryRecord {
                timestamp: SystemTime::UNIX_EPOCH + Duration::from_secs(1),
                message: "old".into(),
            },
        );
        let bytes = bounded_bincode().serialize(&old_record).unwrap();
        tree.insert(
            log_key(repo, SystemTime::UNIX_EPOCH + Duration::from_secs(1)),
            bytes,
        )
        .unwrap();

        let book = LogBook::with_persistence(10, tree.clone());
        book.record(repo, "new");

        assert_eq!(book.prune_old_entries(Duration::from_secs(60)), 1);
        let restarted = LogBook::with_persistence(10, tree);
        assert_eq!(messages(&restarted.recent(repo, 10)), vec!["new"]);
    }
}
