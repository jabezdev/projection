use anyhow::{anyhow, Result};
use serde_json::Value;

use super::plan::{Plan, PlanItem, PlanSong, PlanSummary};

pub fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value["attributes"][key].as_str().map(str::trim).filter(|s| !s.is_empty())
}

fn instant_ms(value: Option<&str>) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(value?).ok().map(|d| d.timestamp_millis())
}

pub fn service_types(body: &Value) -> Vec<(String, String)> {
    body["data"].as_array().into_iter().flatten().filter_map(|t| Some((t["id"].as_str()?.to_string(), text(t, "name")?.to_string()))).collect()
}

pub fn plan_summaries(body: &Value, service_type_id: &str, service_type: &str) -> Vec<PlanSummary> {
    body["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|plan| {
            let title = text(plan, "title").or_else(|| text(plan, "series_title")).or_else(|| text(plan, "dates")).unwrap_or(service_type);
            Some(PlanSummary {
                service_type_id: service_type_id.to_string(),
                service_type: service_type.to_string(),
                plan_id: plan["id"].as_str()?.to_string(),
                title: title.to_string(),
                scheduled_at_ms: instant_ms(text(plan, "sort_date")),
            })
        })
        .collect()
}

fn included<'a>(body: &'a Value, relationship: &Value, kind: &str) -> Option<&'a Value> {
    let id = relationship["data"]["id"].as_str()?;
    body["included"].as_array()?.iter().find(|e| e["type"] == kind && e["id"] == id)
}

fn song_item(item: &Value, body: &Value) -> PlanItem {
    let song = included(body, &item["relationships"]["song"], "Song");
    let arrangement = included(body, &item["relationships"]["arrangement"], "Arrangement");
    let title = song.and_then(|s| text(s, "title")).or_else(|| text(item, "title")).unwrap_or("Song");
    let pick = |from: Option<&Value>, key: &str| from.and_then(|v| text(v, key)).map(str::to_string);
    PlanItem::Song(PlanSong {
        title: title.to_string(),
        ccli: song.and_then(|s| s["attributes"]["ccli_number"].as_i64().map(|n| n.to_string()).or_else(|| text(s, "ccli_number").map(str::to_string))),
        author: pick(song, "author"),
        copyright: pick(song, "copyright"),
        key: text(item, "key_name").map(str::to_string).or_else(|| pick(arrangement, "chord_chart_key")),
        lyrics: pick(arrangement, "lyrics"),
    })
}

fn minutes(item: &Value) -> Option<String> {
    let seconds = item["attributes"]["length"].as_i64().filter(|s| *s > 0)?;
    Some(format!("{} min", (seconds + 30) / 60))
}

pub fn plan_items(body: &Value) -> Vec<PlanItem> {
    let mut items = Vec::new();
    for item in body["data"].as_array().into_iter().flatten() {
        let title = text(item, "title").unwrap_or_default().to_string();
        match item["attributes"]["item_type"].as_str().unwrap_or("item") {
            "header" => items.push(PlanItem::Header { title }),
            "song" => items.push(song_item(item, body)),
            kind => {
                let note = [text(item, "description").map(str::to_string), minutes(item), (kind == "media").then(|| "Media from Planning Center: add the file".to_string())];
                let notes = note.into_iter().flatten().collect::<Vec<_>>().join("\n");
                items.push(PlanItem::Text { title: if title.is_empty() { "Item".into() } else { title }, notes: Some(notes).filter(|n| !n.is_empty()) });
            }
        }
    }
    items
}

pub fn plan(plan_body: &Value, items_body: &Value) -> Result<Plan> {
    let data = &plan_body["data"];
    if !data.is_object() {
        return Err(anyhow!("Planning Center returned no plan"));
    }
    let title = text(data, "title").or_else(|| text(data, "series_title")).or_else(|| text(data, "dates")).unwrap_or("Service").to_string();
    Ok(Plan { title, scheduled_at_ms: instant_ms(text(data, "sort_date")), items: plan_items(items_body) })
}
