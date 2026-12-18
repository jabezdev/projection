use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::scripts;

const START_LIMIT: Duration = Duration::from_secs(90);
const QUIT_LIMIT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct State {
    pub slide: u32,
    pub count: u32,
    pub ended: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Next,
    Previous,
    First,
    Last,
    Goto(u32),
    Poll,
}

impl Step {
    pub fn line(self) -> String {
        match self {
            Step::Next => "next".into(),
            Step::Previous => "previous".into(),
            Step::First => "first".into(),
            Step::Last => "last".into(),
            Step::Goto(slide) => format!("goto {slide}"),
            Step::Poll => "state".into(),
        }
    }
}

#[derive(Deserialize)]
struct Raw {
    #[serde(default)]
    ready: bool,
    #[serde(default)]
    title: String,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    slide: u32,
    #[serde(default)]
    count: u32,
    #[serde(default)]
    ended: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reply {
    Ready(String, State),
    State(State),
    Failed(String),
}

pub(crate) fn parse(line: &str) -> Option<Reply> {
    let raw: Raw = serde_json::from_str(line.trim()).ok()?;
    let state = State { slide: raw.slide, count: raw.count, ended: raw.ended };
    Some(match (raw.error, raw.ready) {
        (Some(error), _) => Reply::Failed(error),
        (None, true) => Reply::Ready(raw.title, state),
        (None, false) => Reply::State(state),
    })
}

pub struct Show {
    child: Mutex<Option<Child>>,
    input: Mutex<ChildStdin>,
    state: Arc<Mutex<State>>,
    title: String,
}

impl Show {
    pub fn open(path: &Path, (width, height): (u32, u32)) -> Result<Show, String> {
        if !cfg!(windows) {
            return Err("Driving PowerPoint works on Windows with PowerPoint installed".into());
        }
        let script = scripts::write(scripts::SLIDESHOW).map_err(|e| format!("{e:#}"))?;
        let mut command = scripts::powershell(&script);
        command.arg("-Path").arg(path).arg("-Width").arg(width.to_string()).arg("-Height").arg(height.to_string());
        Show::start(command)
    }

    pub(crate) fn start(mut command: Command) -> Result<Show, String> {
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("Cannot start PowerShell: {e}"))?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { return Err("Cannot talk to PowerShell".into()) };
        let state = Arc::new(Mutex::new(State::default()));
        let (ready, wait) = mpsc::channel();
        let shared = state.clone();
        std::thread::Builder::new().name("slideshow-reader".into()).spawn(move || {
            let mut first = Some(ready);
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                match (parse(&line), first.take()) {
                    (Some(Reply::Ready(title, now)), Some(first)) => {
                        *shared.lock().expect("show state poisoned") = now;
                        let _ = first.send(Ok(title));
                    }
                    (Some(Reply::Failed(why)), Some(first)) => {
                        let _ = first.send(Err(why));
                    }
                    (Some(Reply::Ready(_, now) | Reply::State(now)), pending) => {
                        *shared.lock().expect("show state poisoned") = now;
                        first = pending;
                    }
                    (Some(Reply::Failed(_)) | None, pending) => first = pending,
                }
            }
            shared.lock().expect("show state poisoned").ended = true;
            if let Some(first) = first {
                let _ = first.send(Err("PowerPoint closed before the show started".into()));
            }
        }).map_err(|e| e.to_string())?;
        let started = Instant::now();
        let title = match wait.recv_timeout(START_LIMIT) {
            Ok(Ok(title)) => title,
            Ok(Err(why)) => return Err(abandon(child, why)),
            Err(_) => return Err(abandon(child, format!("PowerPoint did not start the show within {} seconds", started.elapsed().as_secs()))),
        };
        Ok(Show { child: Mutex::new(Some(child)), input: Mutex::new(input), state, title })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn state(&self) -> State {
        *self.state.lock().expect("show state poisoned")
    }

    pub fn send(&self, step: Step) {
        let mut input = self.input.lock().expect("show input poisoned");
        if writeln!(input, "{}", step.line()).and_then(|()| input.flush()).is_err() {
            self.state.lock().expect("show state poisoned").ended = true;
        }
    }
}

fn abandon(mut child: Child, why: String) -> String {
    let _ = child.kill();
    let _ = child.wait();
    why
}

impl Drop for Show {
    fn drop(&mut self) {
        if let Ok(mut input) = self.input.lock() {
            let _ = writeln!(input, "quit");
            let _ = input.flush();
        }
        let Some(mut child) = self.child.lock().ok().and_then(|mut c| c.take()) else { return };
        let _ = std::thread::Builder::new().name("slideshow-exit".into()).spawn(move || {
            let deadline = Instant::now() + QUIT_LIMIT;
            while Instant::now() < deadline {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        });
    }
}

#[cfg(test)]
mod tests;
