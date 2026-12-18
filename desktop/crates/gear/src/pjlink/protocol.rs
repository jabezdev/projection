use md5::{Digest, Md5};

pub const PORT: u16 = 4352;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Greeting {
    Open,
    Challenge(String),
    Refused,
}

pub fn greeting(line: &str) -> Option<Greeting> {
    let rest = line.trim().strip_prefix("PJLINK ")?;
    match rest.split_once(' ') {
        None if rest == "0" => Some(Greeting::Open),
        None if rest == "ERRA" => Some(Greeting::Refused),
        Some(("1", random)) => Some(Greeting::Challenge(random.to_string())),
        _ => None,
    }
}

pub fn prefix(random: &str, password: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(random.as_bytes());
    hasher.update(password.as_bytes());
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn command(auth: &str, name: &str, argument: &str) -> String {
    format!("{auth}%1{name} {argument}\r")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub name: String,
    pub value: Result<String, Fault>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Undefined,
    OutOfParameter,
    Unavailable,
    Failure,
    Unauthorized,
}

impl Fault {
    pub fn describe(self) -> &'static str {
        match self {
            Fault::Undefined => "the projector does not support that",
            Fault::OutOfParameter => "the projector does not accept that value",
            Fault::Unavailable => "the projector cannot do that right now (it may be warming up or cooling down)",
            Fault::Failure => "the projector reported a failure",
            Fault::Unauthorized => "the projector refused the password",
        }
    }
}

pub fn reply(line: &str) -> Option<Reply> {
    let line = line.trim();
    let body = line.strip_prefix("%1")?;
    let (name, value) = body.split_once('=')?;
    let value = match value {
        "ERR1" => Err(Fault::Undefined),
        "ERR2" => Err(Fault::OutOfParameter),
        "ERR3" => Err(Fault::Unavailable),
        "ERR4" => Err(Fault::Failure),
        "ERRA" => Err(Fault::Unauthorized),
        other => Ok(other.to_string()),
    };
    Some(Reply { name: name.to_string(), value })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greetings_say_whether_a_password_is_needed() {
        assert_eq!(greeting("PJLINK 0\r"), Some(Greeting::Open));
        assert_eq!(greeting("PJLINK 1 498e4a67\r"), Some(Greeting::Challenge("498e4a67".into())));
        assert_eq!(greeting("PJLINK ERRA"), Some(Greeting::Refused));
        assert_eq!(greeting("HTTP/1.1 200"), None);
    }

    #[test]
    fn the_documented_authentication_example() {
        assert_eq!(prefix("498e4a67", "JBMIAProjectorLink"), "5d8409bc1c3fa39749434aa3a5c38682");
    }

    #[test]
    fn commands_and_replies_round_trip() {
        assert_eq!(command("", "POWR", "1"), "%1POWR 1\r");
        assert_eq!(command("abc", "POWR", "?"), "abc%1POWR ?\r");
        assert_eq!(reply("%1POWR=OK\r"), Some(Reply { name: "POWR".into(), value: Ok("OK".into()) }));
        assert_eq!(reply("%1POWR=ERR3"), Some(Reply { name: "POWR".into(), value: Err(Fault::Unavailable) }));
        assert_eq!(reply("%1LAMP=2012 1"), Some(Reply { name: "LAMP".into(), value: Ok("2012 1".into()) }));
        assert_eq!(reply("garbage"), None);
    }
}
