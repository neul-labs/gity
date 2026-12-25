use gity_ipc::{DaemonMetrics, GlobalMetrics, JobKind, JobMetrics};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use sysinfo::{Pid, System};
use tracing::warn;

#[derive(Clone)]
pub struct MetricsRegistry {
    state: Arc<Mutex<MetricsState>>,
    // Kept across calls: sysinfo derives CPU usage from the difference between
    // two refreshes of the same process, so a fresh `System` always reads ~0.
    system: Arc<Mutex<System>>,
}

impl Default for MetricsRegistry {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(MetricsState::default())),
            system: Arc::new(Mutex::new(System::new())),
        }
    }
}

impl MetricsRegistry {
    pub fn record_job_spawned(&self, kind: JobKind) {
        self.update(kind, |metrics| metrics.spawned += 1);
    }

    pub fn record_job_completed(&self, kind: JobKind) {
        self.update(kind, |metrics| metrics.completed += 1);
    }

    pub fn record_job_failed(&self, kind: JobKind) {
        self.update(kind, |metrics| metrics.failed += 1);
    }

    pub fn snapshot(&self) -> DaemonMetrics {
        match self.state.lock() {
            Ok(state) => DaemonMetrics {
                jobs: state.jobs.clone(),
                global: GlobalMetrics::default(),
                repos: Vec::new(),
            },
            Err(err) => {
                warn!("metrics state poisoned: {err}");
                DaemonMetrics::new()
            }
        }
    }

    /// Samples this process's CPU and resident memory.
    ///
    /// Only the daemon's own process is refreshed, and the `System` is reused
    /// between calls. CPU usage is therefore measured over the time since the
    /// previous call; the first call after startup reports 0.
    pub fn resource_snapshot(&self) -> ResourceSnapshot {
        let pid = Pid::from_u32(std::process::id());
        match self.system.lock() {
            Ok(mut system) => {
                system.refresh_process(pid);
                match system.process(pid) {
                    Some(process) => ResourceSnapshot {
                        cpu_percent: process.cpu_usage(),
                        rss_bytes: process.memory() * 1024,
                    },
                    None => ResourceSnapshot::default(),
                }
            }
            Err(err) => {
                warn!("metrics system poisoned: {err}");
                ResourceSnapshot::default()
            }
        }
    }

    fn update(&self, kind: JobKind, mutate: impl FnOnce(&mut JobMetrics)) {
        match self.state.lock() {
            Ok(mut state) => {
                let counters = state.jobs.entry(kind).or_default();
                mutate(counters);
            }
            Err(err) => {
                warn!("metrics state poisoned: {err}");
            }
        }
    }
}

#[derive(Default)]
struct MetricsState {
    jobs: HashMap<JobKind, JobMetrics>,
}

/// CPU and memory for the daemon process. `cpu_percent` covers the time since
/// the previous snapshot taken from the same registry.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResourceSnapshot {
    pub cpu_percent: f32,
    pub rss_bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burn_cpu(duration: std::time::Duration) {
        let start = std::time::Instant::now();
        let mut acc: u64 = 0;
        while start.elapsed() < duration {
            acc = acc.wrapping_add(std::hint::black_box(1));
        }
        std::hint::black_box(acc);
    }

    #[test]
    fn resource_snapshot_reports_cpu_between_calls() {
        let metrics = MetricsRegistry::default();
        // Burn CPU before the first sample too: sysinfo reports nothing until the
        // process has nonzero tick counts, and a fresh test process may have none.
        burn_cpu(std::time::Duration::from_millis(200));
        let _ = metrics.resource_snapshot();
        burn_cpu(std::time::Duration::from_millis(200));

        let snapshot = metrics.resource_snapshot();
        assert!(
            snapshot.cpu_percent > 0.0,
            "expected CPU usage > 0 after busy work, got {}",
            snapshot.cpu_percent
        );
        assert!(snapshot.rss_bytes > 0);
    }

    #[test]
    fn counters_increment_and_snapshot() {
        let metrics = MetricsRegistry::default();
        metrics.record_job_spawned(JobKind::Prefetch);
        metrics.record_job_completed(JobKind::Prefetch);
        metrics.record_job_failed(JobKind::Prefetch);
        metrics.record_job_spawned(JobKind::Maintenance);

        let snapshot = metrics.snapshot();
        let prefetch = snapshot.jobs.get(&JobKind::Prefetch).unwrap();
        assert_eq!(prefetch.spawned, 1);
        assert_eq!(prefetch.completed, 1);
        assert_eq!(prefetch.failed, 1);

        let maintenance = snapshot.jobs.get(&JobKind::Maintenance).unwrap();
        assert_eq!(maintenance.spawned, 1);
        assert_eq!(maintenance.completed, 0);
        assert_eq!(maintenance.failed, 0);
    }
}
