use chrono::{Datelike, NaiveDate};
use serde_json::Value;

pub struct Place {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

pub fn geocode_url(place: &str) -> String {
    format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json", encode(place))
}

pub fn forecast_url(place: &Place, days: u8, fahrenheit: bool) -> String {
    let unit = if fahrenheit { "&temperature_unit=fahrenheit" } else { "" };
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days={}&timezone=auto{unit}",
        place.latitude,
        place.longitude,
        days.clamp(1, 5) + 1
    )
}

pub fn parse_place(body: &str) -> Option<Place> {
    let first = serde_json::from_str::<Value>(body).ok()?.get("results")?.get(0)?.clone();
    Some(Place { name: first.get("name")?.as_str()?.to_string(), latitude: first.get("latitude")?.as_f64()?, longitude: first.get("longitude")?.as_f64()? })
}

pub fn slides(body: &str, place: &str, fahrenheit: bool) -> Vec<String> {
    let Ok(json) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let unit = if fahrenheit { "F" } else { "C" };
    let mut slides = Vec::new();
    if let Some(current) = json.get("current") {
        if let Some(temp) = current.get("temperature_2m").and_then(Value::as_f64) {
            let sky = current.get("weather_code").and_then(Value::as_i64).map(describe).unwrap_or("");
            slides.push(format!("{place}\n\n{}°{unit} {sky}", temp.round()).trim_end().to_string());
        }
    }
    let daily = json.get("daily");
    let list = |key: &str| daily.and_then(|d| d.get(key)).and_then(Value::as_array).cloned().unwrap_or_default();
    let (dates, codes, highs, lows) = (list("time"), list("weather_code"), list("temperature_2m_max"), list("temperature_2m_min"));
    for (index, date) in dates.iter().enumerate().skip(1) {
        let day = date.as_str().and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()).map(|d| weekday(d.weekday())).unwrap_or("");
        let (Some(high), Some(low)) = (highs.get(index).and_then(Value::as_f64), lows.get(index).and_then(Value::as_f64)) else { continue };
        let sky = codes.get(index).and_then(Value::as_i64).map(describe).unwrap_or("");
        slides.push(format!("{day}\n\n{}° to {}°{unit}\n{sky}", low.round(), high.round()).trim_end().to_string());
    }
    slides
}

fn weekday(day: chrono::Weekday) -> &'static str {
    ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][day.num_days_from_monday() as usize]
}

fn describe(code: i64) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=65 => "Rain",
        66 | 67 => "Freezing rain",
        71..=77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95..=99 => "Thunderstorm",
        _ => "",
    }
}

fn encode(text: &str) -> String {
    text.trim().bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORECAST: &str = r#"{"current":{"temperature_2m":30.6,"weather_code":2},"daily":{"time":["2026-12-18","2026-12-19","2026-12-20"],"weather_code":[1,61,95],"temperature_2m_max":[32.0,29.4,28.0],"temperature_2m_min":[25.0,24.2,23.0]}}"#;

    #[test]
    fn the_forecast_becomes_one_slide_for_now_and_one_per_coming_day() {
        let slides = slides(FORECAST, "Manila", false);
        assert_eq!(slides, ["Manila\n\n31°C Partly cloudy", "Saturday\n\n24° to 29°C\nRain", "Sunday\n\n23° to 28°C\nThunderstorm"]);
    }

    #[test]
    fn an_answer_without_data_gives_no_slides() {
        assert!(slides("{}", "Manila", true).is_empty());
        assert!(slides("oops", "Manila", true).is_empty());
    }

    #[test]
    fn places_come_from_the_first_geocoding_result() {
        let place = parse_place(r#"{"results":[{"name":"Cebu City","latitude":10.3,"longitude":123.9}]}"#).unwrap();
        assert_eq!((place.name.as_str(), place.latitude), ("Cebu City", 10.3));
        assert!(parse_place(r#"{"generationtime_ms":0.2}"#).is_none());
    }

    #[test]
    fn urls_encode_the_place_and_the_unit() {
        assert!(geocode_url("San José").contains("name=San%20Jos%C3%A9&"));
        let place = Place { name: "x".into(), latitude: 10.0, longitude: 20.0 };
        assert!(forecast_url(&place, 3, true).contains("forecast_days=4") && forecast_url(&place, 3, true).ends_with("temperature_unit=fahrenheit"));
        assert!(!forecast_url(&place, 3, false).contains("fahrenheit"));
    }
}
