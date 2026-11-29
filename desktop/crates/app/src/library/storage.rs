use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use crossbeam::channel::{unbounded, Receiver, Sender};
use tokio::sync::broadcast;

use core_engine::ServiceStore;
use protocol::model::Service;
use protocol::{EngineEvent, LiveService};

pub trait ServiceWriter: Send + 'static {
    fn load(&self, service_id: &str) -> anyhow::Result<Service>;
    fn save(&self, service: &Service) -> anyhow::Result<()>;
    fn resolve(&self, service: &Service) -> anyhow::Result<LiveService>;
    fn step(&self, service_id: &str, redo: bool) -> anyhow::Result<Option<Service>>;
}

pub type StepReply = Result<Option<Service>, String>;
pub type SaveReply = Result<(), String>;

#[derive(Default)]
struct Replies {
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, Sender<StepReply>>>,
}

struct SaveWaiter {
    expected: Service,
    bound: Option<u64>,
    reply: Sender<SaveReply>,
}

#[derive(Default)]
struct Saves {
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, SaveWaiter>>,
}

#[derive(Default)]
struct Queued {
    count: Mutex<usize>,
    drained: Condvar,
}

#[derive(Clone)]
pub struct StorageWorker<W> {
    writer: Arc<W>,
    saves: Sender<(u64, Service)>,
    queued: Arc<Queued>,
    replies: Arc<Replies>,
    waiters: Arc<Saves>,
}

impl<W: ServiceWriter + Sync> StorageWorker<W> {
    pub fn start(writer: W, events: broadcast::Sender<EngineEvent>) -> anyhow::Result<Self> {
        let writer = Arc::new(writer);
        let queued = Arc::new(Queued::default());
        let waiters = Arc::new(Saves::default());
        let (saves, received) = unbounded();
        {
            let (writer, queued, waiters) = (writer.clone(), queued.clone(), waiters.clone());
            std::thread::Builder::new()
                .name("storage".into())
                .spawn(move || run(&*writer, &received, &queued, &waiters, &events))?;
        }
        Ok(Self { writer, saves, queued, replies: Arc::default(), waiters })
    }

    pub fn expect_save(&self, expected: &Service) -> (u64, Receiver<SaveReply>) {
        let request = self.waiters.next.fetch_add(1, Ordering::Relaxed) + 1;
        let (reply, receiver) = crossbeam::channel::bounded(1);
        let waiter = SaveWaiter { expected: expected.clone(), bound: None, reply };
        self.waiters.waiting.lock().expect("save waiters poisoned").insert(request, waiter);
        (request, receiver)
    }

    pub fn forget_save(&self, request: u64) {
        self.waiters.waiting.lock().expect("save waiters poisoned").remove(&request);
    }

    pub fn expect_step(&self) -> (u64, Receiver<StepReply>) {
        let request = self.replies.next.fetch_add(1, Ordering::Relaxed) + 1;
        let (sender, receiver) = crossbeam::channel::bounded(1);
        self.replies.waiting.lock().expect("replies poisoned").insert(request, sender);
        (request, receiver)
    }

    pub fn forget_step(&self, request: u64) {
        self.replies.waiting.lock().expect("replies poisoned").remove(&request);
    }

    pub fn flush(&self, timeout: Duration) -> bool {
        let count = self.queued.count.lock().expect("storage queue poisoned");
        let (count, _) = self
            .queued
            .drained
            .wait_timeout_while(count, timeout, |count| *count > 0)
            .expect("storage queue poisoned");
        *count == 0
    }
}

const LOAD_WAIT: Duration = Duration::from_secs(10);

impl<W: ServiceWriter + Sync> ServiceStore for StorageWorker<W> {
    fn load_service(&self, service_id: &str) -> anyhow::Result<LiveService> {
        if !self.flush(LOAD_WAIT) {
            log::warn!("Loading service {service_id} while earlier saves are still being written");
        }
        let service = self.writer.load(service_id)?;
        self.writer.resolve(&service)
    }

    fn save_service(&self, service: &Service) -> anyhow::Result<LiveService> {
        *self.queued.count.lock().expect("storage queue poisoned") += 1;
        if !self.enqueue(service) {
            self.finished(1);
            anyhow::bail!("The storage worker has stopped");
        }
        self.writer.resolve(service)
    }

    fn resolve_service(&self, service: &Service) -> anyhow::Result<LiveService> {
        self.writer.resolve(service)
    }

    fn step_service(&self, service_id: &str, redo: bool, request: u64) -> anyhow::Result<Option<LiveService>> {
        let stepped = if self.flush(LOAD_WAIT) { self.writer.step(service_id, redo) } else { Err(anyhow::anyhow!("earlier saves are still being written")) };
        if let Some(reply) = self.replies.waiting.lock().expect("replies poisoned").remove(&request) {
            let _ = reply.send(stepped.as_ref().map(Clone::clone).map_err(|e| format!("{e:#}")));
        }
        stepped?.map(|service| self.writer.resolve(&service)).transpose()
    }
}

impl<W> StorageWorker<W> {
    fn enqueue(&self, service: &Service) -> bool {
        let mut waiting = self.waiters.waiting.lock().expect("save waiters poisoned");
        let sequence = self.waiters.next.fetch_add(1, Ordering::Relaxed) + 1;
        for waiter in waiting.values_mut().filter(|w| w.expected.id == service.id) {
            // A different same-service command may reach storage before this one.
            // Never acknowledge it as the expected edit. Once bound, a later
            // coalesced write can still settle this request.
            if *service == waiter.expected && waiter.bound.is_none() {
                waiter.bound = Some(sequence);
            }
        }
        self.saves.send((sequence, service.clone())).is_ok()
    }

    fn finished(&self, saves: usize) {
        finish(&self.queued, saves);
    }
}

fn finish(queued: &Queued, saves: usize) {
    let mut count = queued.count.lock().expect("storage queue poisoned");
    *count = count.saturating_sub(saves);
    if *count == 0 {
        queued.drained.notify_all();
    }
}

fn settle(saves: &Saves, id: &str, written: u64, result: &SaveReply) {
    let mut waiting = saves.waiting.lock().expect("save waiters poisoned");
    let done: Vec<u64> = waiting.iter().filter(|(_, w)| w.expected.id == id && w.bound.is_some_and(|bound| bound <= written)).map(|(request, _)| *request).collect();
    for request in done {
        if let Some(waiter) = waiting.remove(&request) {
            let _ = waiter.reply.send(result.clone());
        }
    }
}

fn run<W: ServiceWriter>(writer: &W, saves: &Receiver<(u64, Service)>, queued: &Queued, waiters: &Saves, events: &broadcast::Sender<EngineEvent>) {
    while let Ok(first) = saves.recv() {
        let mut batch = vec![first];
        batch.extend(saves.try_iter());
        let count = batch.len();
        let mut latest: Vec<(u64, Service)> = Vec::new();
        for (sequence, service) in batch {
            match latest.last_mut() {
                Some((last_sequence, last)) if last.id == service.id => (*last_sequence, *last) = (sequence, service),
                _ => latest.push((sequence, service)),
            }
        }
        for (sequence, service) in latest {
            let result = writer.save(&service).map_err(|e| format!("Failed to save service {}: {e:#}", service.id));
            if let Err(message) = &result {
                log::error!("{message}");
                let _ = events.send(EngineEvent::Error { source: "service".into(), message: message.clone(), recoverable: true });
            }
            settle(waiters, &service.id, sequence, &result);
        }
        finish(queued, count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Default)]
    struct SlowDisk {
        written: Mutex<Vec<(String, String)>>,
        blocked: AtomicBool,
        fail: AtomicBool,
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
}
