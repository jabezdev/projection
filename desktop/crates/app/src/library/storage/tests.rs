use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[derive(Default)]
struct SlowDisk {
    written: Mutex<Vec<(String, String)>>,
    blocked: AtomicBool,
    fail: AtomicBool,
    flaky: AtomicUsize,
}

impl ServiceWriter for Arc<SlowDisk> {
    fn load(&self, service_id: &str) -> anyhow::Result<Service> {
        let written = self.written.lock().unwrap();
        let title = written.iter().rev().find(|(id, _)| id == service_id).map(|(_, title)| title.clone()).unwrap_or_default();
        Ok(service(service_id, &title))
    }

    fn save(&self, service: &Service) -> anyhow::Result<()> {
        while self.blocked.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(5));
        }
        anyhow::ensure!(!self.fail.load(Ordering::Acquire), "disk full");
        anyhow::ensure!(self.flaky.fetch_update(Ordering::AcqRel, Ordering::Acquire, |left| left.checked_sub(1)).is_err(), "file locked");
        self.written.lock().unwrap().push((service.id.clone(), service.title.clone()));
        Ok(())
    }

    fn resolve(&self, service: &Service) -> anyhow::Result<LiveService> {
        Ok(LiveService { service: service.clone(), items: Vec::new() })
    }

    fn step(&self, service_id: &str, _redo: bool) -> anyhow::Result<Option<Service>> {
        let written = self.written.lock().unwrap();
        Ok(written.iter().rev().find(|(id, _)| id == service_id).map(|(id, title)| service(id, &format!("{title} undone"))))
    }
}

fn service(id: &str, title: &str) -> Service {
    Service { id: id.into(), scheduled_at_ms: 0, title: title.into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() }
}

#[test]
fn saves_return_at_once_and_loads_see_every_earlier_save() {
    let disk = Arc::new(SlowDisk::default());
    disk.blocked.store(true, Ordering::Release);
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    for name in ["a", "b", "c"] {
        store.save_service(&service("1", name)).unwrap();
    }
    assert!(!store.flush(Duration::from_millis(50)), "the disk is still blocked");
    disk.blocked.store(false, Ordering::Release);
    assert_eq!(store.load_service("1").unwrap().service.title, "c");
    let written = disk.written.lock().unwrap();
    assert_eq!(written.last(), Some(&("1".to_string(), "c".to_string())));
    assert!(written.len() <= 3, "bursts of saves of one service may merge");
}

#[test]
fn saves_of_different_services_are_all_written_in_order() {
    let disk = Arc::new(SlowDisk::default());
    disk.blocked.store(true, Ordering::Release);
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    store.save_service(&service("1", "first")).unwrap();
    store.save_service(&service("2", "second")).unwrap();
    store.save_service(&service("1", "third")).unwrap();
    disk.blocked.store(false, Ordering::Release);
    assert!(store.flush(Duration::from_secs(5)));
    let written = disk.written.lock().unwrap().clone();
    let names: Vec<_> = written.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, ["first", "second", "third"], "only adjacent saves of one service merge");
}

#[test]
fn undo_waits_for_earlier_saves_and_answers_the_waiting_command() {
    let disk = Arc::new(SlowDisk::default());
    disk.blocked.store(true, Ordering::Release);
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    store.save_service(&service("1", "first")).unwrap();
    store.save_service(&service("2", "other")).unwrap();
    store.save_service(&service("1", "second")).unwrap();
    let (request, reply) = store.expect_step();
    let unblock = {
        let disk = disk.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            disk.blocked.store(false, Ordering::Release);
        })
    };
    let live = store.step_service("1", false, request).unwrap();
    unblock.join().unwrap();
    assert_eq!(live.map(|l| l.service.title).as_deref(), Some("second undone"), "the step saw every earlier save");
    assert_eq!(reply.try_recv().unwrap().unwrap().map(|s| s.title).as_deref(), Some("second undone"));
}

fn unblock_soon(disk: &Arc<SlowDisk>) {
    let disk = disk.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        disk.blocked.store(false, Ordering::Release);
    });
}

#[test]
fn a_save_waiter_is_answered_only_once_its_document_is_written() {
    let disk = Arc::new(SlowDisk::default());
    disk.blocked.store(true, Ordering::Release);
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    let edited = service("1", "edited");
    let (_, reply) = store.expect_save(&edited);
    store.save_service(&edited).unwrap();
    assert!(reply.recv_timeout(Duration::from_millis(50)).is_err(), "nothing is durable while the disk is blocked");
    unblock_soon(&disk);
    assert_eq!(reply.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(()));
    assert_eq!(disk.written.lock().unwrap().last(), Some(&("1".to_string(), "edited".to_string())));
}

#[test]
fn a_save_waiter_reports_a_failed_write() {
    let disk = Arc::new(SlowDisk::default());
    disk.fail.store(true, Ordering::Release);
    let (events, _errors) = broadcast::channel(8);
    let store = StorageWorker::start(disk, events).unwrap();
    let edited = service("2", "lost");
    let (_, reply) = store.expect_save(&edited);
    store.save_service(&edited).unwrap();
    let error = reply.recv_timeout(Duration::from_secs(5)).unwrap().unwrap_err();
    assert!(error.contains("disk full"), "{error}");
}

#[test]
fn coalesced_saves_answer_waiters_of_both_the_dropped_and_the_written_document() {
    let disk = Arc::new(SlowDisk::default());
    disk.blocked.store(true, Ordering::Release);
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    store.save_service(&service("1", "older")).unwrap();
    let (first, second) = (service("1", "first"), service("1", "second"));
    let (_, first_reply) = store.expect_save(&first);
    let (_, dropped_reply) = store.expect_save(&service("1", "never enqueued"));
    store.save_service(&first).unwrap();
    let (_, second_reply) = store.expect_save(&second);
    store.save_service(&second).unwrap();
    unblock_soon(&disk);
    assert_eq!(first_reply.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(()));
    assert_eq!(second_reply.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(()));
    assert!(dropped_reply.try_recv().is_err(), "a document that never reached storage cannot be acknowledged");
    assert_eq!(disk.written.lock().unwrap().last(), Some(&("1".to_string(), "second".to_string())));
}

#[test]
fn an_earlier_queued_save_does_not_answer_a_later_waiter_or_another_service() {
    let disk = Arc::new(SlowDisk::default());
    disk.blocked.store(true, Ordering::Release);
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    store.save_service(&service("1", "earlier")).unwrap();
    let wanted = service("1", "wanted");
    let (_, reply) = store.expect_save(&wanted);
    let (_, other) = store.expect_save(&service("2", "elsewhere"));
    store.save_service(&service("3", "unrelated")).unwrap();
    disk.blocked.store(false, Ordering::Release);
    assert!(store.flush(Duration::from_secs(5)));
    assert!(reply.try_recv().is_err(), "the earlier document was written before this save was enqueued");
    assert!(other.try_recv().is_err());
    store.save_service(&wanted).unwrap();
    assert_eq!(reply.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(()));
}


#[test]
fn a_different_same_service_save_cannot_acknowledge_an_unbound_edit() {
    let disk = Arc::new(SlowDisk::default());
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk, events).unwrap();
    let expected = service("1", "expected");
    let (_, reply) = store.expect_save(&expected);
    store.save_service(&service("1", "unrelated edit")).unwrap();
    assert!(store.flush(Duration::from_secs(5)));
    assert!(reply.try_recv().is_err());
    store.save_service(&expected).unwrap();
    assert_eq!(reply.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(()));
}

#[test]
fn a_forgotten_save_waiter_is_removed() {
    let disk = Arc::new(SlowDisk::default());
    let (events, _) = broadcast::channel(8);
    let store = StorageWorker::start(disk, events).unwrap();
    let edited = service("1", "edited");
    let (request, reply) = store.expect_save(&edited);
    assert_eq!(store.waiters.waiting.lock().unwrap().len(), 1);
    store.forget_save(request);
    assert!(store.waiters.waiting.lock().unwrap().is_empty());
    store.save_service(&edited).unwrap();
    assert!(store.flush(Duration::from_secs(5)));
    assert!(reply.try_recv().is_err());
}

#[test]
fn a_failed_save_is_reported_as_an_engine_error() {
    let disk = Arc::new(SlowDisk::default());
    disk.fail.store(true, Ordering::Release);
    let (events, mut errors) = broadcast::channel(8);
    let store = StorageWorker::start(disk, events).unwrap();
    store.save_service(&service("4", "lost")).unwrap();
    assert!(store.flush(Duration::from_secs(5)));
    match errors.try_recv() {
        Ok(EngineEvent::Error { source, message, .. }) => {
            assert_eq!(source, "service");
            assert!(message.contains("disk full"), "{message}");
        }
        other => panic!("expected a save error, got {other:?}"),
    }
}

#[test]
fn a_save_that_fails_briefly_is_tried_again_and_succeeds() {
    let disk = Arc::new(SlowDisk::default());
    disk.flaky.store(2, Ordering::Release);
    let (events, mut errors) = broadcast::channel(8);
    let store = StorageWorker::start(disk.clone(), events).unwrap();
    store.save_service(&service("5", "kept")).unwrap();
    assert!(store.flush(Duration::from_secs(5)));
    assert_eq!(disk.written.lock().unwrap().last(), Some(&("5".to_string(), "kept".to_string())));
    assert!(errors.try_recv().is_err());
}

#[test]
fn a_save_that_keeps_failing_leaves_a_copy_of_the_changes() {
    let dir = std::env::temp_dir().join(format!("magi-notsaved-{}", uuid::Uuid::new_v4()));
    let disk = Arc::new(SlowDisk::default());
    disk.fail.store(true, Ordering::Release);
    let (events, mut errors) = broadcast::channel(8);
    let store = StorageWorker::start_keeping_copies(disk, events, Some(dir.clone())).unwrap();
    store.save_service(&service("6", "precious")).unwrap();
    assert!(store.flush(Duration::from_secs(5)));
    let Ok(EngineEvent::Error { message, .. }) = errors.try_recv() else { panic!("expected a save error") };
    assert!(message.contains("A copy of your changes was kept at"), "{message}");
    let copy = std::fs::read_dir(&dir).unwrap().next().unwrap().unwrap().path();
    assert!(std::fs::read_to_string(copy).unwrap().contains("precious"));
    std::fs::remove_dir_all(dir).unwrap();
}
