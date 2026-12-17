mod report;
mod send;
mod store;

use std::path::Path;
use std::sync::Mutex;

pub use report::Report;
pub use send::{address, post};
pub use store::{all, handle_all, mark_handled, pending};

use crate::startup::{NoticeAction, StartupNotice};
use crate::system::logging::logs_dir;

pub const ASK: &str = "ask";
pub const ALWAYS: &str = "always";
pub const NEVER: &str = "never";

static GRAPHICS: Mutex<String> = Mutex::new(String::new());

pub fn note_graphics(label: &str) {
    if let Ok(mut graphics) = GRAPHICS.lock() {
        *graphics = label.to_string();
    }
}

fn graphics() -> String {
    GRAPHICS.try_lock().map(|graphics| graphics.clone()).unwrap_or_default()
}

pub fn record_panic(info: &std::panic::PanicHookInfo<'_>) {
    let thread = std::thread::current();
    let payload = info.payload();
    let message = payload.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
    let location = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
    let backtrace = std::backtrace::Backtrace::force_capture().to_string();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
    let report = Report::panic(now, thread.name().unwrap_or("unnamed"), &location, &message, &backtrace, &graphics());
    let _ = store::save(&logs_dir(), &report);
}

pub fn startup(logs: &Path, unclean: bool, consent: &str, now_ms: i64) -> Option<StartupNotice> {
    if consent == NEVER {
        handle_all(logs);
        return None;
    }
    if unclean && pending(logs).is_none() {
        let _ = store::save(logs, &Report::unexpected_exit(now_ms, &graphics()));
    }
    let report = pending(logs)?;
    match (consent, address()) {
        (ALWAYS, Some(url)) => {
            let (logs, sending) = (logs.to_path_buf(), report.clone());
            tauri::async_runtime::spawn(async move {
                match post(&url, &sending).await {
                    Ok(()) => { let _ = mark_handled(&logs, &sending.id); }
                    Err(e) => log::warn!("{e}"),
                }
            });
            Some(StartupNotice::new(
                "A crash report is being sent",
                format!("PALTO crashed last time ({}). You allowed crash reports, so a short report with no songs, names or files is being sent.", report.summary()),
                "Nothing to do. You can change this in System settings, Crash reports.",
            ).with(NoticeAction::System))
        }
        _ => Some(StartupNotice::new(
            "PALTO saved a crash report",
            format!("PALTO crashed last time ({}). The report holds the version, the computer type and where the error happened, never songs, names or files. Nothing is sent unless you say so.", report.summary()),
            "Open System settings, Crash reports, to send it, copy it or throw it away.",
        ).with(NoticeAction::System)),
    }
}
