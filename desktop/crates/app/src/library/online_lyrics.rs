use std::time::Duration;

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

const ENDPOINT: &str = "https://lrclib.net/api/search";
const LIMIT: usize = 12;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OnlineSong {
    pub id: u64,
    pub title: String,
    pub artist: String,
    pub lyrics: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: u64,
    #[serde(default)]
    track_name: String,
    #[serde(default)]
    artist_name: String,
    #[serde(default)]
    instrumental: bool,
    #[serde(default)]
    plain_lyrics: Option<String>,
}

pub fn parse(body: &str) -> Result<Vec<OnlineSong>> {
    let entries: Vec<Entry> = serde_json::from_str(body).map_err(|_| anyhow!("The lyrics service answered with something unexpected"))?;
    Ok(entries
        .into_iter()
        .filter(|e| !e.instrumental && !e.track_name.trim().is_empty())
        .filter_map(|e| {
            let lyrics = e.plain_lyrics.map(|text| text.replace("\r\n", "\n").trim().to_string()).filter(|text| !text.is_empty())?;
            Some(OnlineSong { id: e.id, title: e.track_name.trim().into(), artist: e.artist_name.trim().into(), lyrics })
        })
        .take(LIMIT)
        .collect())
}

pub async fn search(query: &str) -> Result<Vec<OnlineSong>> {
    let query = query.trim();
    if query.chars().count() < 3 {
        return Err(anyhow!("Type at least three letters of the title or a line"));
    }
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(5)).timeout(Duration::from_secs(10)).user_agent("PALTO lyrics search").build()?;
    let response = client.get(reqwest::Url::parse_with_params(ENDPOINT, [("q", query)])?).send().await.map_err(|_| anyhow!("Could not reach the lyrics service. Check the internet connection, or add the song by hand"))?;
    if !response.status().is_success() {
        return Err(anyhow!("The lyrics service is not answering right now ({}). Try again later, or add the song by hand", response.status().as_u16()));
    }
    let body = response.text().await.map_err(|_| anyhow!("The lyrics service stopped answering. Try again"))?;
    parse(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_only_songs_with_words_and_are_capped() {
        let body = r#"[
            {"id":1,"trackName":"Amazing Grace","artistName":"Choir","instrumental":false,"plainLyrics":"Amazing grace\r\nhow sweet\n\nthe sound","syncedLyrics":"[00:01.00] x"},
            {"id":2,"trackName":"Amazing Grace","artistName":"Band","instrumental":true,"plainLyrics":null},
            {"id":3,"trackName":"No words","artistName":"X","plainLyrics":"  "},
            {"id":4,"trackName":" ","artistName":"X","plainLyrics":"words"}
        ]"#;
        let found = parse(body).unwrap();
        assert_eq!(found, vec![OnlineSong { id: 1, title: "Amazing Grace".into(), artist: "Choir".into(), lyrics: "Amazing grace\nhow sweet\n\nthe sound".into() }]);
        let many: Vec<_> = (0..30).map(|i| format!(r#"{{"id":{i},"trackName":"T{i}","artistName":"A","plainLyrics":"x"}}"#)).collect();
        assert_eq!(parse(&format!("[{}]", many.join(","))).unwrap().len(), LIMIT);
    }

    #[test]
    fn nonsense_answers_become_a_friendly_error() {
        assert!(parse("<html>").unwrap_err().to_string().contains("unexpected"));
    }

    #[tokio::test]
    async fn short_searches_are_refused_without_touching_the_network() {
        assert!(search(" ab ").await.unwrap_err().to_string().contains("three letters"));
    }
}
