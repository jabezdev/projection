use std::net::{SocketAddr, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Result};
use speech::models::{local_port, server_command};
use speech::settings::SpeechSettings;

const START_WAIT: Duration = Duration::from_secs(40);

pub struct Server(Option<Child>);

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn open(port: u16) -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok()
}

pub fn ensure(settings: &SpeechSettings, stop: &std::sync::atomic::AtomicBool) -> Result<Server> {
    let Some(port) = local_port(&settings.stt_url) else { return Ok(Server(None)) };
    if open(port) || settings.server_program.trim().is_empty() {
        return Ok(Server(None));
    }
    if settings.server_model.trim().is_empty() {
        bail!("No speech model is chosen. Download one in Settings, Speech and AI.");
    }
    if !std::path::Path::new(settings.server_model.trim()).is_file() {
        bail!("The speech model file is missing. Download it again in Settings, Speech and AI.");
    }
    let mut command = Command::new(settings.server_program.trim());
    command.args(server_command(settings.server_model.trim(), port)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|e| anyhow!("The speech program could not start ({e}). Check its path in Settings, Speech and AI."))?;
    let started = Instant::now();
    while started.elapsed() < START_WAIT && !stop.load(std::sync::atomic::Ordering::Acquire) {
        if let Ok(Some(status)) = child.try_wait() {
            bail!("The speech program stopped right away ({status}). Check its path and the model in Settings, Speech and AI.");
        }
        if open(port) {
            return Ok(Server(Some(child)));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = child.kill();
    bail!("The speech program did not start listening in time. Try the Tiny model, or start it yourself and set its address.")
}
