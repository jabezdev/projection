pub fn export_url(address: &str) -> Result<String, String> {
    let text = address.trim();
    let after = text.split_once("docs.google.com/presentation/d/").map(|(_, rest)| rest).ok_or("Paste the address of a Google Slides deck (docs.google.com/presentation/d/...)")?;
    if after.starts_with("e/") {
        return Err("This is a deck published to the web, which Google does not let PALTO save. Open it and choose Share, then Anyone with the link, and paste that address".into());
    }
    let id: String = after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    if id.len() < 10 {
        return Err("This Google Slides address has no deck code in it. Copy the whole address from the browser".into());
    }
    Ok(format!("https://docs.google.com/presentation/d/{id}/export/pdf"))
}

pub fn file_name(disposition: &str) -> Option<String> {
    let (_, rest) = disposition.split_once("filename=\"")?;
    let name = rest.split('"').next()?.trim_end_matches(".pdf").trim();
    Some(name.to_string()).filter(|n| !n.is_empty())
}

pub fn is_pdf(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%PDF")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_decks_become_pdf_export_addresses() {
        assert_eq!(export_url("https://docs.google.com/presentation/d/1AbCdEfGhIjKlMn/edit#slide=id.p"), Ok("https://docs.google.com/presentation/d/1AbCdEfGhIjKlMn/export/pdf".into()));
        assert!(export_url("https://docs.google.com/presentation/d/e/2PACX-1vT/pub?start=false").unwrap_err().contains("published to the web"));
        assert!(export_url("https://example.com/deck").is_err());
        assert!(export_url("https://docs.google.com/presentation/d/").unwrap_err().contains("deck code"));
    }

    #[test]
    fn the_deck_name_comes_from_the_download_header() {
        assert_eq!(file_name("attachment; filename=\"Sunday Sermon.pdf\"; filename*=UTF-8''Sunday%20Sermon.pdf"), Some("Sunday Sermon".into()));
        assert_eq!(file_name("inline"), None);
    }

    #[test]
    fn only_real_pdfs_pass() {
        assert!(is_pdf(b"%PDF-1.7 ..."));
        assert!(!is_pdf(b"<!doctype html>"));
    }
}
