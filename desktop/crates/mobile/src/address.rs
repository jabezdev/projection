pub const DEFAULT_PORT: u16 = 8080;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub host: String,
    pub port: u16,
}

impl Address {
    pub fn url(&self) -> String {
        format!("http://{}:{}/", self.host, self.port)
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}

pub fn parse(text: &str) -> Option<Address> {
    let text = text.trim().trim_start_matches("http://").split('/').next()?.trim();
    if text.is_empty() || text.contains(char::is_whitespace) {
        return None;
    }
    let (host, port) = match text.rsplit_once(':') {
        Some((host, port)) => (host, port.parse::<u16>().ok().filter(|port| *port > 0)?),
        None => (text, DEFAULT_PORT),
    };
    let valid = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    valid.then(|| Address { host: host.to_ascii_lowercase(), port })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_address_gets_the_default_port() {
        assert_eq!(parse("192.168.1.20").unwrap().to_string(), "192.168.1.20:8080");
    }

    #[test]
    fn a_pasted_link_is_reduced_to_host_and_port() {
        let address = parse(" http://Palto.local:9090/remote ").unwrap();
        assert_eq!(address.url(), "http://palto.local:9090/");
    }

    #[test]
    fn nonsense_is_refused() {
        for text in ["", "   ", "two words", "host:notaport", "host:0", ":8080", "https://x y"] {
            assert!(parse(text).is_none(), "{text:?}");
        }
    }
}
