use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;

use super::protocol::{self, Greeting, Reply};
use crate::link::{CONNECT_TIMEOUT, REPLY_TIMEOUT};

#[derive(Debug, Clone)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub password: String,
}

async fn line(reader: &mut BufReader<TcpStream>) -> Result<String, String> {
    let mut text = String::new();
    let mut bytes = Vec::new();
    let read = timeout(REPLY_TIMEOUT, reader.read_until(b'\r', &mut bytes))
        .await
        .map_err(|_| "The projector did not answer.".to_string())?
        .map_err(|e| format!("The connection to the projector broke ({e})."))?;
    if read == 0 {
        return Err("The projector closed the connection.".into());
    }
    text.push_str(&String::from_utf8_lossy(&bytes));
    Ok(text)
}

pub async fn exchange(target: &Target, commands: &[(&str, &str)]) -> Result<Vec<Reply>, String> {
    let address = format!("{}:{}", target.host, target.port);
    let stream = timeout(CONNECT_TIMEOUT, TcpStream::connect(&address))
        .await
        .map_err(|_| format!("Cannot reach the projector at {address}. Is it on the network and switched on?"))?
        .map_err(|_| format!("Cannot reach the projector at {address}. Is it on the network and switched on?"))?;
    let mut reader = BufReader::new(stream);
    let auth = match protocol::greeting(&line(&mut reader).await?) {
        Some(Greeting::Open) => String::new(),
        Some(Greeting::Challenge(_)) if target.password.is_empty() => return Err("The projector asks for a password. Enter it here.".into()),
        Some(Greeting::Challenge(random)) => protocol::prefix(&random, &target.password),
        Some(Greeting::Refused) => return Err("The projector refused the connection (wrong password, or another program is connected to it).".into()),
        None => return Err(format!("{address} is not a PJLink projector.")),
    };
    let mut replies = Vec::new();
    for (name, argument) in commands {
        reader.get_mut().write_all(protocol::command(&auth, name, argument).as_bytes()).await.map_err(|e| e.to_string())?;
        let text = line(&mut reader).await?;
        if text.trim() == "PJLINK ERRA" {
            return Err("The projector refused the password.".into());
        }
        replies.push(protocol::reply(&text).ok_or_else(|| format!("The projector sent something unexpected ({}).", text.trim()))?);
    }
    Ok(replies)
}
