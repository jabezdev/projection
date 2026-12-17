use std::sync::{Mutex, OnceLock};

use render_engine::profile::{RenderTimings, StageStats};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

pub const DRAW_MEAN_MS: f64 = 6.0;
pub const GPU_MEAN_MS: f64 = 12.0;
pub const MEMORY_MB: u64 = 1500;
const WINDOWS_TO_SLOW: u32 = 3;
const WINDOWS_TO_RECOVER: u32 = 3;
const MEMORY_EVERY: u32 = 6;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Status {
    pub slow: bool,
    pub detail: String,
}

#[derive(Default)]
struct Monitor {
    over: u32,
    under: u32,
    slow: bool,
    detail: String,
}

impl Monitor {
    fn feed(&mut self, breaches: &[String]) -> Option<Status> {
        if breaches.is_empty() {
            self.over = 0;
            self.under += 1;
            if self.slow && self.under >= WINDOWS_TO_RECOVER {
                self.slow = false;
                self.detail.clear();
                return Some(self.status());
            }
            return None;
        }
        self.under = 0;
        self.over += 1;
        self.detail = breaches.join("; ");
        if !self.slow && self.over >= WINDOWS_TO_SLOW {
            self.slow = true;
            return Some(self.status());
        }
        None
    }

    fn status(&self) -> Status {
        Status { slow: self.slow, detail: self.detail.clone() }
    }
}

pub fn breaches(timings: &RenderTimings, memory_mb: Option<u64>) -> Vec<String> {
    let mut found = Vec::new();
    for (name, index) in [("projection", 0), ("confidence", 1)] {
        let (draw, gpu): (StageStats, StageStats) = (timings.draw[index], timings.gpu[index]);
        if draw.count > 0 && draw.mean_ms() > DRAW_MEAN_MS {
            found.push(format!("the {name} screen takes {:.1} ms to prepare a frame (budget {DRAW_MEAN_MS} ms)", draw.mean_ms()));
        }
        if gpu.count > 0 && gpu.mean_ms() > GPU_MEAN_MS {
            found.push(format!("the {name} screen takes {:.1} ms to draw a frame (budget {GPU_MEAN_MS} ms)", gpu.mean_ms()));
        }
    }
    if let Some(used) = memory_mb.filter(|used| *used > MEMORY_MB) {
        found.push(format!("PALTO uses {used} MB of memory (budget {MEMORY_MB} MB)"));
    }
    found
}

type Listener = Box<dyn Fn(&Status) + Send + Sync>;

static MONITOR: Mutex<Option<Monitor>> = Mutex::new(None);
static LISTENER: OnceLock<Listener> = OnceLock::new();
static SAMPLER: Mutex<Option<(System, u32)>> = Mutex::new(None);

pub fn on_change(listener: impl Fn(&Status) + Send + Sync + 'static) {
    let _ = LISTENER.set(Box::new(listener));
}

pub fn current() -> Status {
    MONITOR.lock().ok().and_then(|monitor| monitor.as_ref().map(Monitor::status)).unwrap_or(Status { slow: false, detail: String::new() })
}

fn memory_mb() -> Option<u64> {
    let mut sampler = SAMPLER.lock().ok()?;
    let (system, tick) = sampler.get_or_insert_with(|| (System::new().expect("system information"), 0));
    *tick += 1;
    if (*tick - 1) % MEMORY_EVERY != 0 {
        return None;
    }
    let pid = sysinfo::get_current_pid().ok()?;
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), false, ProcessRefreshKind::nothing().with_memory());
    Some(system.process(pid)?.memory() / (1024 * 1024))
}

pub fn observe(timings: &RenderTimings) {
    let busy = timings.draw.iter().any(|stage| stage.count > 0);
    if !busy {
        return;
    }
    let found = breaches(timings, memory_mb());
    let changed = MONITOR.lock().ok().and_then(|mut monitor| monitor.get_or_insert_with(Monitor::default).feed(&found));
    if let Some(status) = changed {
        if status.slow {
            log::warn!("Over the performance budget: {}", status.detail);
        } else {
            log::info!("Back within the performance budget");
        }
        if let Some(listener) = LISTENER.get() {
            listener(&status);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(mean_ms: f64) -> StageStats {
        StageStats { count: 10, total_us: (mean_ms * 10_000.0) as u64, max_us: 0 }
    }

    fn timings(draw: f64, gpu: f64) -> RenderTimings {
        RenderTimings { upload: StageStats::default(), draw: [stage(draw), StageStats::default()], gpu: [stage(gpu), StageStats::default()] }
    }

    #[test]
    fn a_frame_inside_the_budget_has_no_breach() {
        assert!(breaches(&timings(2.0, 5.0), Some(400)).is_empty());
    }

    #[test]
    fn each_part_over_its_limit_is_named() {
        let found = breaches(&timings(9.0, 20.0), Some(2000));
        assert_eq!(found.len(), 3);
        assert!(found[0].contains("projection") && found[0].contains("prepare"));
        assert!(found[2].contains("2000 MB"));
    }

    #[test]
    fn an_idle_screen_is_never_blamed() {
        assert!(breaches(&RenderTimings::default(), None).is_empty());
    }

    #[test]
    fn slow_is_only_reported_after_several_windows_and_cleared_after_several_good_ones() {
        let mut monitor = Monitor::default();
        let bad = vec!["slow".to_string()];
        assert!(monitor.feed(&bad).is_none());
        assert!(monitor.feed(&bad).is_none());
        assert!(monitor.feed(&bad).is_some_and(|status| status.slow));
        assert!(monitor.feed(&bad).is_none());
        assert!(monitor.feed(&[]).is_none());
        assert!(monitor.feed(&bad).is_none());
        assert!(monitor.feed(&[]).is_none());
        assert!(monitor.feed(&[]).is_none());
        assert!(monitor.feed(&[]).is_some_and(|status| !status.slow));
    }

    #[test]
    fn one_slow_window_does_not_count_when_good_ones_come_between() {
        let mut monitor = Monitor::default();
        let bad = vec!["slow".to_string()];
        for _ in 0..5 {
            assert!(monitor.feed(&bad).is_none());
            assert!(monitor.feed(&[]).is_none());
        }
    }
}
