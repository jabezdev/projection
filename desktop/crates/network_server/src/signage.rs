use std::path::Path;

use serde::Serialize;

const MAX_IMAGE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Default, Serialize)]
pub struct SignageSlide {
    pub id: String,
    pub title: String,
    pub body: String,
    pub has_image: bool,
    pub duration_secs: Option<u32>,
    #[serde(skip_serializing)]
    pub image_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SignageAlert {
    pub text: String,
    pub severity: String,
    pub style: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SignagePayload {
    pub enabled: bool,
    pub title: String,
    pub tagline: String,
    pub show_clock: bool,
    pub clock_24h: bool,
    pub show_logo: bool,
    pub logo_available: bool,
    #[serde(skip_serializing)]
    pub logo_path: Option<String>,
    pub show_live_status: bool,
    pub mirror_live: bool,
    pub service_title: Option<String>,
    pub live_text: String,
    pub live_caption: String,
    pub display: String,
    pub interval_secs: u32,
    pub shuffle: bool,
    pub slides: Vec<SignageSlide>,
    pub alert: Option<SignageAlert>,
}

pub fn content_type_for_image(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

pub fn read_allowed_image(path: &str) -> Option<(&'static str, Vec<u8>)> {
    let p = Path::new(path.trim());
    let content_type = content_type_for_image(p)?;
    let meta = std::fs::metadata(p).ok()?;
    if !meta.is_file() || meta.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let bytes = std::fs::read(p).ok()?;
    Some((content_type, bytes))
}

pub fn is_signage_path(path: &str) -> bool {
    path == "/signage"
        || path == "/signage/"
        || path == "/signage.css"
        || path == "/signage.js"
        || path == "/api/signage"
        || path == "/api/signage/logo"
        || path.starts_with("/api/signage/image/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_signage_routes_and_image_types() {
        assert!(is_signage_path("/signage"));
        assert!(is_signage_path("/api/signage"));
        assert!(is_signage_path("/api/signage/image/ann-1"));
        assert!(!is_signage_path("/api/check"));
        assert_eq!(content_type_for_image(Path::new("slide.PNG")), Some("image/png"));
        assert_eq!(content_type_for_image(Path::new("video.mp4")), None);
    }

    #[test]
    fn payload_omits_filesystem_paths_from_json() {
        let payload = SignagePayload {
            enabled: true,
            title: "Welcome".into(),
            logo_path: Some("/secret/logo.png".into()),
            slides: vec![SignageSlide {
                id: "s1".into(),
                title: "Event".into(),
                body: "Details".into(),
                has_image: true,
                duration_secs: None,
                image_path: Some("/secret/event.png".into()),
            }],
            ..Default::default()
        };
        let json = serde_json::to_string(&payload).unwrap();
        assert!(!json.contains("/secret/"));
        assert!(json.contains("\"has_image\":true"));
    }
}
