use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    ProPresenter,
    OpenLp,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Target {
    pub name: String,
    pub enabled: bool,
    pub kind: Kind,
    pub host: String,
    pub port: u16,
    pub next: Request,
    pub previous: Request,
    pub clear: Request,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PresentersSettings {
    pub enabled: bool,
    pub targets: Vec<Target>,
    pub text_file: String,
}

fn request(method: &str, path: &str, body: &str) -> Request {
    Request { method: method.into(), path: path.into(), body: body.into() }
}

impl Kind {
    pub fn default_port(self) -> u16 {
        match self {
            Kind::ProPresenter => 1025,
            Kind::OpenLp => 4316,
            Kind::Custom => 80,
        }
    }
}

impl Target {
    pub fn port(&self) -> u16 {
        if self.port == 0 { self.kind.default_port() } else { self.port }
    }

    pub fn next(&self) -> Request {
        match self.kind {
            Kind::ProPresenter => request("GET", "/v1/trigger/next", ""),
            Kind::OpenLp => request("POST", "/api/v2/controller/progress", r#"{"action":"next"}"#),
            Kind::Custom => self.next.clone(),
        }
    }

    pub fn previous(&self) -> Request {
        match self.kind {
            Kind::ProPresenter => request("GET", "/v1/trigger/previous", ""),
            Kind::OpenLp => request("POST", "/api/v2/controller/progress", r#"{"action":"previous"}"#),
            Kind::Custom => self.previous.clone(),
        }
    }

    pub fn clear(&self) -> Request {
        match self.kind {
            Kind::ProPresenter => request("GET", "/v1/clear/layer/slide", ""),
            Kind::OpenLp => request("POST", "/api/v2/core/display", r#"{"display":"blank"}"#),
            Kind::Custom => self.clear.clone(),
        }
    }

    pub fn probe(&self) -> Option<Request> {
        match self.kind {
            Kind::ProPresenter => Some(request("GET", "/version", "")),
            Kind::OpenLp => Some(request("GET", "/api/v2/core/system", "")),
            Kind::Custom => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_know_their_own_requests_and_ports() {
        let pro = Target { kind: Kind::ProPresenter, ..Target::default() };
        assert_eq!((pro.port(), pro.next().path.as_str()), (1025, "/v1/trigger/next"));
        let open = Target { kind: Kind::OpenLp, port: 5000, ..Target::default() };
        assert_eq!((open.port(), open.clear().method.as_str()), (5000, "POST"));
        let custom = Target { kind: Kind::Custom, next: request("GET", "/next", ""), ..Target::default() };
        assert_eq!(custom.next().path, "/next");
        assert!(custom.probe().is_none());
    }
}
