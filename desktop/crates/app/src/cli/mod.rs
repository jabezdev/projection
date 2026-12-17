mod client;
mod mcp;
mod verbs;

use client::Connection;

const HELP: &str = "PALTO command line

Usage: palto [--host H] [--port N] [--token T] <command>

  state                       what is on the screens now
  actions                     every action and the values it takes
  log [count]                 the latest actions that were run
  <action> [on|off] [values]  run an action, for example:
      palto next
      palto black on
      palto timer_start 300
      palto stage_message \"Wrap up\"
  mcp [--allow view|navigate|operate]
                              start an MCP server on standard input and output
                              for an AI assistant (default: view only)

PALTO must be running. On this computer no token is needed. For another
computer, make a token in Settings, Remote and pass it with --token or PALTO_TOKEN.
Replies are JSON. The exit code is 0 when the action was accepted.";

struct Options {
    host: String,
    port: Option<u16>,
    token: Option<String>,
    rest: Vec<String>,
}

fn options(args: Vec<String>) -> Result<Options, String> {
    let mut options = Options { host: std::env::var("PALTO_HOST").unwrap_or_else(|_| "127.0.0.1".into()), port: std::env::var("PALTO_PORT").ok().and_then(|p| p.parse().ok()), token: std::env::var("PALTO_TOKEN").ok().filter(|t| !t.is_empty()), rest: Vec::new() };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--host" => options.host = value("--host")?,
            "--port" => options.port = Some(value("--port")?.parse().map_err(|_| "--port needs a number such as 8080".to_string())?),
            "--token" => options.token = Some(value("--token")?),
            _ => options.rest.push(arg),
        }
    }
    Ok(options)
}

fn attach_console() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
}

pub fn run(args: Vec<String>) -> Option<i32> {
    if args.is_empty() {
        return None;
    }
    attach_console();
    Some(match execute(args) {
        Ok(()) => 0,
        Err(message) => {
            eprintln!("palto: {message}");
            1
        }
    })
}

fn execute(args: Vec<String>) -> Result<(), String> {
    let options = options(args)?;
    let Some((verb, rest)) = options.rest.split_first() else { return Err("Say what to do, for example: palto next. See palto help.".into()) };
    if matches!(verb.as_str(), "help" | "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if matches!(verb.as_str(), "version" | "--version") {
        println!("PALTO {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let data_dir = crate::system::logging::logs_dir().parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    let connection = Connection { host: options.host, port: options.port.unwrap_or_else(|| client::saved_port(&data_dir)), token: options.token };
    if verb == "mcp" {
        return mcp::serve(&connection, mcp::level(rest)?);
    }
    let (status, body) = verbs::request(verb, rest, &connection)?;
    finish(status, &body)
}

fn finish(status: u16, body: &str) -> Result<(), String> {
    if (200..300).contains(&status) {
        println!("{body}");
        return Ok(());
    }
    let reason = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v.get("error").and_then(|e| e.as_str().map(str::to_string)));
    Err(reason.unwrap_or_else(|| format!("PALTO answered {status}")))
}
