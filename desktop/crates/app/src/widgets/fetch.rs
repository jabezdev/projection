use std::time::Duration;

use anyhow::{bail, Context, Result};
use protocol::model::Widget;

use super::weather::{self, Place};
use super::{rss, Db};

const BODY_LIMIT: usize = 512 * 1024;
const TIMEOUT: Duration = Duration::from_secs(10);

pub fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder().user_agent(concat!("PALTO/", env!("CARGO_PKG_VERSION"))).connect_timeout(TIMEOUT).timeout(TIMEOUT).build()?)
}

pub async fn steps(http: &reqwest::Client, db: &Db, widget: &Widget) -> Result<Vec<String>> {
    match widget {
        Widget::Feed { url, count } => {
            let body = get(http, url.trim()).await?;
            Ok(rss::headlines(&body, (*count).clamp(1, 20) as usize))
        }
        Widget::Weather { place, days, fahrenheit } => {
            let found = place_of(http, db, place).await?;
            let body = get(http, &weather::forecast_url(&found, *days, *fahrenheit)).await?;
            Ok(weather::slides(&body, &found.name, *fahrenheit))
        }
        _ => Ok(Vec::new()),
    }
}

async fn place_of(http: &reqwest::Client, db: &Db, place: &str) -> Result<Place> {
    let key = format!("widget-geo:{}", place.trim().to_lowercase());
    if let Some(saved) = db.lock()?.meta(&key)?.and_then(|v| parse_saved(&v)) {
        return Ok(saved);
    }
    let found = weather::parse_place(&get(http, &weather::geocode_url(place)).await?).with_context(|| format!("No place called {place}"))?;
    db.lock()?.set_meta(&key, &format!("{}\t{}\t{}", found.latitude, found.longitude, found.name))?;
    Ok(found)
}

fn parse_saved(value: &str) -> Option<Place> {
    let mut parts = value.splitn(3, '\t');
    Some(Place { latitude: parts.next()?.parse().ok()?, longitude: parts.next()?.parse().ok()?, name: parts.next()?.to_string() })
}

async fn get(http: &reqwest::Client, url: &str) -> Result<String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        bail!("{url} is not a web address");
    }
    let mut response = http.get(url).send().await?.error_for_status()?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        body.extend_from_slice(&chunk);
        if body.len() > BODY_LIMIT {
            bail!("{url} sent more than {} KB", BODY_LIMIT / 1024);
        }
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}
