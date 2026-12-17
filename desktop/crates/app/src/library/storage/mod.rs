use std::collections::HashMap;
use std::path::PathBuf;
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

mod retry;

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
    #[cfg(test)]
    pub fn start(writer: W, events: broadcast::Sender<EngineEvent>) -> anyhow::Result<Self> {
        Self::start_keeping_copies(writer, events, None)
    }

    pub fn start_keeping_copies(writer: W, events: broadcast::Sender<EngineEvent>, copies: Option<PathBuf>) -> anyhow::Result<Self> {
        let writer = Arc::new(writer);
        let queued = Arc::new(Queued::default());
        let waiters = Arc::new(Saves::default());
        let (saves, received) = unbounded();
        {
            let (writer, queued, waiters) = (writer.clone(), queued.clone(), waiters.clone());
            std::thread::Builder::new()
                .name("storage".into())
                .spawn(move || run(&*writer, &received, &queued, &waiters, &events, copies.as_deref()))?;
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

fn run<W: ServiceWriter>(writer: &W, saves: &Receiver<(u64, Service)>, queued: &Queued, waiters: &Saves, events: &broadcast::Sender<EngineEvent>, copies: Option<&std::path::Path>) {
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
            let result = retry::save_with_retry(writer, &service).map_err(|e| {
                let kept = copies.and_then(|dir| retry::keep_copy(dir, &service, crate::now_ms()));
                let note = kept.map(|path| format!(" A copy of your changes was kept at {}.", path.display())).unwrap_or_default();
                format!("Failed to save service {}: {e:#}.{note}", service.id)
            });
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
mod tests;
