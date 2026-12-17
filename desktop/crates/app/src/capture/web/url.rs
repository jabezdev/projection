use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageKind {
    Page,
    Video,
    Slides,
    Canva,
}

impl PageKind {
    pub fn steps(self) -> bool {
        matches!(self, PageKind::Slides | PageKind::Canva)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub url: String,
    pub kind: PageKind,
    pub label: String,
}

pub fn parse(text: &str) -> Result<Target, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Paste the address of a web page, a YouTube video, Google Slides or Canva design".into());
    }
    if !text.contains("://") {
        if let Some((head, tail)) = text.split_once(':') {
            if head.chars().all(|c| c.is_ascii_alphabetic()) && !tail.chars().take_while(|c| *c != '/').all(|c| c.is_ascii_digit()) {
                return Err("Only http and https addresses can be shown".into());
            }
        }
    }
    let with_scheme = if text.contains("://") { text.to_string() } else { format!("https://{text}") };
    let url = Url::parse(&with_scheme).map_err(|_| format!("\"{text}\" is not a web address"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only http and https addresses can be shown".into());
    }
    let Some(host) = url.host_str().map(|h| h.trim_start_matches("www.").trim_start_matches("m.").to_ascii_lowercase()) else {
        return Err(format!("\"{text}\" is not a web address"));
    };
    if !host.contains('.') && host != "localhost" {
        return Err(format!("\"{text}\" is not a web address"));
    }
    let found = match host.as_str() {
        "youtube.com" | "youtube-nocookie.com" | "youtu.be" | "music.youtube.com" => youtube(&url, &host),
        "vimeo.com" | "player.vimeo.com" => vimeo(&url),
        "docs.google.com" => slides(&url),
        "canva.com" => canva(&url),
        _ => None,
    };
    Ok(found.unwrap_or_else(|| Target { url: url.to_string(), kind: PageKind::Page, label: host }))
}

fn start_seconds(url: &Url) -> u64 {
    let value = url.query_pairs().find(|(k, _)| k == "t" || k == "start").map(|(_, v)| v.into_owned()).or_else(|| url.fragment().and_then(|f| f.strip_prefix("t=")).map(str::to_string));
    let Some(value) = value else { return 0 };
    if let Ok(seconds) = value.trim_end_matches('s').parse::<u64>() {
        return seconds;
    }
    let (mut total, mut number) = (0u64, 0u64);
    for c in value.chars() {
        match c {
            '0'..='9' => number = number * 10 + c.to_digit(10).unwrap_or(0) as u64,
            'h' => (total, number) = (total + number * 3600, 0),
            'm' => (total, number) = (total + number * 60, 0),
            's' => (total, number) = (total + number, 0),
            _ => return 0,
        }
    }
    total
}

fn youtube(url: &Url, host: &str) -> Option<Target> {
    let segments: Vec<&str> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
    let id = if host == "youtu.be" {
        segments.first().copied()?.to_string()
    } else {
        match segments.as_slice() {
            ["watch"] => url.query_pairs().find(|(k, _)| k == "v").map(|(_, v)| v.into_owned())?,
            ["embed" | "shorts" | "live" | "v", id, ..] => (*id).to_string(),
            _ => return None,
        }
    };
    if id.len() < 6 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    let mut embed = format!("https://www.youtube-nocookie.com/embed/{id}?autoplay=1&rel=0&playsinline=1&iv_load_policy=3");
    let start = start_seconds(url);
    if start > 0 {
        embed.push_str(&format!("&start={start}"));
    }
    if let Some((_, list)) = url.query_pairs().find(|(k, _)| k == "list") {
        if list.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            embed.push_str(&format!("&list={list}"));
        }
    }
    Some(Target { url: embed, kind: PageKind::Video, label: "YouTube".into() })
}

fn vimeo(url: &Url) -> Option<Target> {
    let id = url.path_segments()?.filter(|s| !s.is_empty()).find(|s| s.chars().all(|c| c.is_ascii_digit()))?.to_string();
    Some(Target { url: format!("https://player.vimeo.com/video/{id}?autoplay=1"), kind: PageKind::Video, label: "Vimeo".into() })
}

fn slides(url: &Url) -> Option<Target> {
    let segments: Vec<&str> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
    let rest = match segments.as_slice() {
        ["presentation", "d", "e", published, ..] => format!("e/{published}"),
        ["presentation", "d", id, ..] => (*id).to_string(),
        _ => return None,
    };
    Some(Target { url: format!("https://docs.google.com/presentation/d/{rest}/embed?start=false&loop=false&delayms=3000&rm=minimal"), kind: PageKind::Slides, label: "Google Slides".into() })
}

fn canva(url: &Url) -> Option<Target> {
    let segments: Vec<&str> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segments.as_slice() {
        ["design", id, token, "view" | "watch" | "edit"] => Some(Target { url: format!("https://www.canva.com/design/{id}/{token}/view?embed"), kind: PageKind::Canva, label: "Canva".into() }),
        ["design", ..] => Some(Target { url: url.to_string(), kind: PageKind::Canva, label: "Canva".into() }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> String {
        parse(text).unwrap().url
    }

    #[test]
    fn plain_addresses_get_https_and_other_schemes_are_refused() {
        assert_eq!(url("example.com/news"), "https://example.com/news");
        assert_eq!(parse("example.com/news").unwrap().kind, PageKind::Page);
        assert!(parse("file:///etc/passwd").is_err());
        assert!(parse("javascript:alert(1)").is_err());
        assert!(parse("  ").is_err());
        assert!(parse("not a url").is_err());
    }

    #[test]
    fn every_youtube_link_shape_becomes_the_same_embed() {
        let embed = "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?autoplay=1&rel=0&playsinline=1&iv_load_policy=3";
        for link in ["https://www.youtube.com/watch?v=dQw4w9WgXcQ", "youtube.com/watch?v=dQw4w9WgXcQ&feature=share", "https://youtu.be/dQw4w9WgXcQ", "https://m.youtube.com/embed/dQw4w9WgXcQ", "https://youtube.com/shorts/dQw4w9WgXcQ"] {
            assert_eq!(url(link), embed, "{link}");
            assert_eq!(parse(link).unwrap().kind, PageKind::Video);
        }
        assert!(url("https://youtu.be/dQw4w9WgXcQ?t=1m30s").ends_with("&start=90"));
        assert!(url("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=45").ends_with("&start=45"));
        assert_eq!(parse("https://www.youtube.com/").unwrap().kind, PageKind::Page);
    }

    #[test]
    fn google_slides_open_in_the_clean_embed_player() {
        let target = parse("https://docs.google.com/presentation/d/1AbC-dEf_123/edit#slide=id.p").unwrap();
        assert_eq!(target.url, "https://docs.google.com/presentation/d/1AbC-dEf_123/embed?start=false&loop=false&delayms=3000&rm=minimal");
        assert!(target.kind.steps());
        assert!(url("https://docs.google.com/presentation/d/e/2PACX-abc/pub?start=true").contains("/d/e/2PACX-abc/embed"));
        assert_eq!(parse("https://docs.google.com/document/d/1/edit").unwrap().kind, PageKind::Page);
    }

    #[test]
    fn canva_designs_and_vimeo_videos_are_recognised() {
        let canva = parse("https://www.canva.com/design/DAFabc123/xYz9_TOKEN/view?utm_content=x").unwrap();
        assert_eq!(canva.url, "https://www.canva.com/design/DAFabc123/xYz9_TOKEN/view?embed");
        assert!(canva.kind.steps());
        assert_eq!(url("https://vimeo.com/76979871"), "https://player.vimeo.com/video/76979871?autoplay=1");
    }
}
