use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default, serde::Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JobStatus {
    pub running: bool,
    pub label: String,
    pub progress: f64,
    pub media_id: Option<String>,
    pub error: Option<String>,
    pub cancelled: bool,
}

#[derive(Default)]
struct Slot {
    status: JobStatus,
    cancel: Option<Arc<AtomicBool>>,
}

static CURRENT: Mutex<Slot> = Mutex::new(Slot { status: JobStatus { running: false, label: String::new(), progress: 0.0, media_id: None, error: None, cancelled: false }, cancel: None });

fn slot() -> std::sync::MutexGuard<'static, Slot> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn begin(label: String) -> Result<Arc<AtomicBool>, String> {
    let mut slot = slot();
    if slot.status.running {
        return Err("Another file is still being prepared. Wait for it to finish or cancel it first.".into());
    }
    let cancel = Arc::new(AtomicBool::new(false));
    slot.cancel = Some(cancel.clone());
    slot.status = JobStatus { running: true, label, ..Default::default() };
    Ok(cancel)
}

pub fn progress(value: f64) {
    slot().status.progress = value;
}

pub fn finish(result: Result<Option<String>, String>) {
    let mut slot = slot();
    let cancelled = slot.cancel.as_ref().is_some_and(|c| c.load(Ordering::Acquire));
    slot.cancel = None;
    let label = std::mem::take(&mut slot.status.label);
    slot.status = match result {
        Ok(media_id) => JobStatus { label, progress: 1.0, media_id, cancelled, ..Default::default() },
        Err(error) => JobStatus { label, error: Some(error), ..Default::default() },
    };
}

pub fn status() -> JobStatus {
    slot().status.clone()
}

pub fn cancel() {
    if let Some(cancel) = &slot().cancel {
        cancel.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_job_at_a_time_and_cancel_is_remembered() {
        let cancel = begin("Lighter copy of Welcome".into()).unwrap();
        assert!(begin("Second".into()).is_err());
        progress(0.4);
        assert_eq!(status().progress, 0.4);
        super::cancel();
        assert!(cancel.load(Ordering::Acquire));
        finish(Ok(None));
        let done = status();
        assert!(!done.running && done.cancelled && done.media_id.is_none());
        assert!(begin("Next".into()).is_ok());
        finish(Err("Disk full".into()));
        assert_eq!(status().error.as_deref(), Some("Disk full"));
    }
}
