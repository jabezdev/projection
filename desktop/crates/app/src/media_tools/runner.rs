use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const STDERR_TAIL: usize = 600;

pub enum Outcome {
    Finished,
    Cancelled,
}

pub fn ffmpeg_exe() -> Option<PathBuf> {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let beside = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join(name))).filter(|path| path.is_file());
    beside.or_else(|| std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths).map(|dir| dir.join(name)).find(|path| path.is_file())))
}

pub fn progress_of(line: &str, total_us: u64) -> Option<f64> {
    let done: u64 = line.strip_prefix("out_time_us=")?.trim().parse().ok()?;
    (total_us > 0).then(|| (done as f64 / total_us as f64).clamp(0.0, 1.0))
}

pub fn run(exe: &Path, args: &[String], total_us: u64, cancel: &AtomicBool, progress: impl Fn(f64)) -> Result<Outcome, String> {
    let mut command = Command::new(exe);
    command.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    let mut child = command.spawn().map_err(|e| format!("Starting FFmpeg: {e}"))?;
    let stdout = child.stdout.take().ok_or("FFmpeg gave no progress output")?;
    let mut stderr = child.stderr.take().ok_or("FFmpeg gave no error output")?;
    let (lines, received) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    loop {
        match received.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                if let Some(value) = progress_of(&line, total_us) {
                    progress(value);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if cancel.load(Ordering::Acquire) {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Outcome::Cancelled);
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let text = errors.join().unwrap_or_default();
    if status.success() {
        return Ok(Outcome::Finished);
    }
    let tail: String = text.trim().chars().rev().take(STDERR_TAIL).collect::<Vec<_>>().into_iter().rev().collect();
    Err(if tail.is_empty() { format!("FFmpeg stopped with {status}") } else { tail })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_lines_become_a_fraction_of_the_clip() {
        assert_eq!(progress_of("out_time_us=2500000", 10_000_000), Some(0.25));
        assert_eq!(progress_of("out_time_us=20000000", 10_000_000), Some(1.0));
        assert_eq!(progress_of("frame=12", 10_000_000), None);
        assert_eq!(progress_of("out_time_us=5", 0), None);
    }

    #[test]
    fn a_cancelled_run_stops_the_process() {
        let Some(exe) = ffmpeg_exe() else { return };
        let cancel = AtomicBool::new(true);
        let args: Vec<String> = ["-nostdin", "-v", "error", "-progress", "pipe:1", "-f", "lavfi", "-i", "testsrc=size=640x360:rate=30:duration=600", "-f", "null", "-"].map(String::from).to_vec();
        assert!(matches!(run(&exe, &args, 600_000_000, &cancel, |_| {}), Ok(Outcome::Cancelled)));
    }

    #[test]
    fn a_failing_run_reports_what_ffmpeg_said() {
        let Some(exe) = ffmpeg_exe() else { return };
        let args: Vec<String> = ["-nostdin", "-v", "error", "-i", "/definitely/not/here.mp4", "-f", "null", "-"].map(String::from).to_vec();
        let error = match run(&exe, &args, 0, &AtomicBool::new(false), |_| {}) {
            Err(e) => e,
            Ok(_) => panic!("missing input should fail"),
        };
        assert!(error.contains("not/here.mp4"), "{error}");
    }
}
