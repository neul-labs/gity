use gity_ipc::RepoStatusDetail;
use sha1::{Digest, Sha1};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub struct StatusCache {
    dir: PathBuf,
}

impl StatusCache {
    pub fn new(base: &Path) -> io::Result<Self> {
        let dir = base.join("status_cache");
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    pub fn load(&self, repo_path: &Path) -> io::Result<Option<RepoStatusDetail>> {
        let path = self.cache_path(repo_path);
        if !path.exists() {
            return Ok(None);
        }
        let data = fs::read_to_string(path)?;
        let detail = serde_json::from_str(&data)?;
        Ok(Some(detail))
    }

    /// Like [`StatusCache::load`], but treats an unreadable or corrupt entry
    /// as a cache miss and prints a warning, so a bad file never makes
    /// `gity status` fail. The entry is overwritten by the next `store`.
    pub fn load_or_miss(&self, repo_path: &Path) -> Option<RepoStatusDetail> {
        match self.load(repo_path) {
            Ok(detail) => detail,
            Err(err) => {
                eprintln!(
                    "warning: ignoring unreadable status cache entry {}: {err}",
                    self.cache_path(repo_path).display()
                );
                None
            }
        }
    }

    /// Write the entry to a temporary file in the cache directory and rename
    /// it into place, so a crash mid-write cannot leave a half-written file.
    pub fn store(&self, detail: &RepoStatusDetail) -> io::Result<()> {
        let path = self.cache_path(&detail.repo_path);
        let data = serde_json::to_string(detail)?;
        let tmp_path = path.with_extension(format!("json.{}.tmp", std::process::id()));
        if let Err(err) = fs::write(&tmp_path, data).and_then(|()| fs::rename(&tmp_path, &path)) {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
        Ok(())
    }

    fn cache_path(&self, repo_path: &Path) -> PathBuf {
        let mut hasher = Sha1::new();
        hasher.update(repo_path.to_string_lossy().as_bytes());
        let filename = format!("{}.json", hex::encode(hasher.finalize()));
        self.dir.join(filename)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn detail(repo: &str, generation: u64) -> RepoStatusDetail {
        RepoStatusDetail {
            repo_path: PathBuf::from(repo),
            dirty_paths: vec![PathBuf::from("src/lib.rs"), PathBuf::from("README.md")],
            generation,
        }
    }

    fn cache_files(cache: &StatusCache) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = fs::read_dir(&cache.dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        files
    }

    #[test]
    fn new_creates_status_cache_directory() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();
        assert!(base.path().join("status_cache").is_dir());
        assert_eq!(cache.dir, base.path().join("status_cache"));
    }

    #[test]
    fn load_returns_none_for_unknown_repo() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();
        assert_eq!(cache.load(Path::new("/repos/unknown")).unwrap(), None);
    }

    #[test]
    fn store_then_load_round_trips() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();
        let expected = detail("/repos/one", 7);

        cache.store(&expected).unwrap();

        assert_eq!(cache.load(Path::new("/repos/one")).unwrap(), Some(expected));
    }

    #[test]
    fn different_repos_get_different_files() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();

        cache.store(&detail("/repos/one", 1)).unwrap();
        cache.store(&detail("/repos/two", 2)).unwrap();

        assert_ne!(
            cache.cache_path(Path::new("/repos/one")),
            cache.cache_path(Path::new("/repos/two"))
        );
        assert_eq!(cache_files(&cache).len(), 2);
        assert_eq!(
            cache
                .load(Path::new("/repos/one"))
                .unwrap()
                .unwrap()
                .generation,
            1
        );
        assert_eq!(
            cache
                .load(Path::new("/repos/two"))
                .unwrap()
                .unwrap()
                .generation,
            2
        );
    }

    #[test]
    fn store_leaves_no_temporary_file_behind() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();

        cache.store(&detail("/repos/one", 1)).unwrap();
        cache.store(&detail("/repos/one", 2)).unwrap();

        assert_eq!(
            cache_files(&cache),
            vec![cache.cache_path(Path::new("/repos/one"))]
        );
        assert_eq!(
            cache
                .load(Path::new("/repos/one"))
                .unwrap()
                .unwrap()
                .generation,
            2
        );
    }

    #[test]
    fn corrupt_file_makes_load_fail() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();
        let repo = Path::new("/repos/one");
        fs::write(
            cache.cache_path(repo),
            "{\"repo_path\": \"/repos/one\", \"dirty",
        )
        .unwrap();

        assert!(cache.load(repo).is_err());
    }

    #[test]
    fn corrupt_file_is_a_cache_miss_and_is_overwritten() {
        let base = tempdir().unwrap();
        let cache = StatusCache::new(base.path()).unwrap();
        let repo = Path::new("/repos/one");
        fs::write(cache.cache_path(repo), "not json").unwrap();

        assert_eq!(cache.load_or_miss(repo), None);

        let fresh = detail("/repos/one", 3);
        cache.store(&fresh).unwrap();
        assert_eq!(cache.load_or_miss(repo), Some(fresh));
    }
}
