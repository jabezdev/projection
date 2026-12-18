use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use network_server::http::Request;
use network_server::pages::{OutputPages, PageReply, OUTPUT_PREFIX};

use crate::store::FrameStore;

const VIEWER: &str = include_str!("../viewer/viewer.html");

pub struct Pages {
    store: Arc<FrameStore>,
    keys: RwLock<HashMap<String, String>>,
}

impl Pages {
    pub fn new(store: Arc<FrameStore>) -> Self {
        Self { store, keys: RwLock::default() }
    }

    pub fn set_keys(&self, keys: HashMap<String, String>) {
        *self.keys.write().expect("keys poisoned") = keys;
    }

    fn allowed(&self, id: &str, request: &Request) -> bool {
        let given = request.param("key").unwrap_or_default();
        self.keys.read().expect("keys poisoned").get(id).is_some_and(|key| !key.is_empty() && key == given)
    }
}

impl OutputPages for Pages {
    fn reply(&self, path: &str, request: &Request) -> PageReply {
        let rest = path.strip_prefix(OUTPUT_PREFIX).unwrap_or_default();
        let (id, what) = rest.split_once('/').unwrap_or((rest, ""));
        if id.is_empty() {
            return PageReply::NotFound;
        }
        if !self.allowed(id, request) {
            return PageReply::Forbidden;
        }
        match what {
            "" => PageReply::Body { content_type: "text/html; charset=utf-8", bytes: Arc::new(VIEWER.as_bytes().to_vec()) },
            "events" => PageReply::Events { versions: self.store.subscribe(id) },
            "frame.png" | "frame.jpg" => match self.store.picture(id, what == "frame.png") {
                Some(picture) => PageReply::Body { content_type: picture.content_type, bytes: picture.bytes },
                None => PageReply::NotFound,
            },
            _ => PageReply::NotFound,
        }
    }
}

#[cfg(test)]
mod tests {
    use network_server::http::parse;

    use super::*;
    use crate::store::test_frame;

    fn request(target: &str) -> Request {
        parse(format!("GET {target} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).unwrap().unwrap()
    }

    fn pages() -> Pages {
        let store = Arc::new(FrameStore::default());
        store.publish(&test_frame("feed", 1, false));
        let pages = Pages::new(store);
        pages.set_keys(HashMap::from([("feed".into(), "k3y".into())]));
        pages
    }

    fn kind(reply: &PageReply) -> &'static str {
        match reply {
            PageReply::NotFound => "not found",
            PageReply::Forbidden => "forbidden",
            PageReply::Body { content_type, .. } if content_type.starts_with("text/html") => "page",
            PageReply::Body { .. } => "picture",
            PageReply::Events { .. } => "events",
        }
    }

    #[test]
    fn every_address_needs_the_outputs_own_key() {
        let pages = pages();
        for target in ["/output/feed", "/output/feed/events", "/output/feed/frame.png"] {
            let (path, _) = target.split_once('?').unwrap_or((target, ""));
            assert_eq!(kind(&pages.reply(path, &request(target))), "forbidden", "{target} without a key");
            assert_eq!(kind(&pages.reply(path, &request(&format!("{target}?key=nope")))), "forbidden");
        }
        assert_eq!(kind(&pages.reply("/output/other", &request("/output/other?key=k3y"))), "forbidden");
    }

    #[test]
    fn the_key_opens_the_page_the_events_and_the_pictures() {
        let pages = pages();
        assert_eq!(kind(&pages.reply("/output/feed", &request("/output/feed?key=k3y"))), "page");
        assert_eq!(kind(&pages.reply("/output/feed/events", &request("/output/feed/events?key=k3y"))), "events");
        assert_eq!(kind(&pages.reply("/output/feed/frame.png", &request("/output/feed/frame.png?key=k3y&v=1"))), "picture");
        assert_eq!(kind(&pages.reply("/output/feed/frame.jpg", &request("/output/feed/frame.jpg?key=k3y"))), "picture");
        assert_eq!(kind(&pages.reply("/output/feed/secret", &request("/output/feed/secret?key=k3y"))), "not found");
        assert_eq!(kind(&pages.reply("/output/", &request("/output/?key=k3y"))), "not found");
    }
}
