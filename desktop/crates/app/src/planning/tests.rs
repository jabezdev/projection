use serde_json::json;

use super::credentials::Credentials;
use super::plan::PlanItem;
use super::{fetch, pco, references};

fn items_body() -> serde_json::Value {
    json!({
        "data": [
            { "id": "1", "type": "Item", "attributes": { "title": "Welcome", "item_type": "header" }, "relationships": {} },
            { "id": "2", "type": "Item", "attributes": { "title": "Amazing Grace", "item_type": "song", "key_name": "G", "length": 300 },
              "relationships": { "song": { "data": { "type": "Song", "id": "10" } }, "arrangement": { "data": { "type": "Arrangement", "id": "20" } } } },
            { "id": "3", "type": "Item", "attributes": { "title": "Announcements", "item_type": "item", "description": "Pastor reads", "length": 180 }, "relationships": {} },
            { "id": "4", "type": "Item", "attributes": { "title": "Welcome video", "item_type": "media" }, "relationships": {} },
            { "id": "5", "type": "Item", "attributes": { "title": "No song", "item_type": "song" }, "relationships": { "song": { "data": null } } }
        ],
        "included": [
            { "id": "10", "type": "Song", "attributes": { "title": "Amazing Grace (My Chains Are Gone)", "author": "John Newton", "copyright": "Public domain", "ccli_number": 4755360 } },
            { "id": "20", "type": "Arrangement", "attributes": { "chord_chart_key": "A", "lyrics": "Verse 1\nAmazing grace\n\nChorus\nMy chains are gone" } }
        ]
    })
}

#[test]
fn songs_carry_credits_key_and_lyrics_from_the_included_records() {
    let items = pco::plan_items(&items_body());
    let PlanItem::Song(song) = &items[1] else { panic!("song expected") };
    assert_eq!(song.title, "Amazing Grace (My Chains Are Gone)");
    assert_eq!(song.ccli.as_deref(), Some("4755360"));
    assert_eq!(song.author.as_deref(), Some("John Newton"));
    assert_eq!(song.key.as_deref(), Some("G"));
    assert!(song.lyrics.as_deref().unwrap().starts_with("Verse 1"));
}

#[test]
fn headers_items_and_media_map_to_the_shared_plan_shape() {
    let items = pco::plan_items(&items_body());
    assert_eq!(items[0], PlanItem::Header { title: "Welcome".into() });
    assert_eq!(items[2], PlanItem::Text { title: "Announcements".into(), notes: Some("Pastor reads\n3 min".into()) });
    assert!(matches!(&items[3], PlanItem::Text { notes: Some(n), .. } if n.contains("add the file")));
    assert!(matches!(&items[4], PlanItem::Song(s) if s.title == "No song" && s.ccli.is_none()));
}

#[test]
fn plans_list_with_their_service_date() {
    let body = json!({ "data": [
        { "id": "7", "attributes": { "title": "Advent 3", "sort_date": "2026-12-13T10:00:00Z" } },
        { "id": "8", "attributes": { "title": "", "dates": "Dec 20, 2026" } }
    ] });
    let plans = pco::plan_summaries(&body, "1", "Sunday");
    assert_eq!(plans[0].scheduled_at_ms, Some(1_797_156_000_000));
    assert_eq!(plans[1].title, "Dec 20, 2026");
    assert_eq!(plans[1].scheduled_at_ms, None);
}

#[test]
fn a_plan_needs_data() {
    assert!(pco::plan(&json!({}), &json!({})).is_err());
    let plan = pco::plan(&json!({ "data": { "attributes": { "series_title": "Hope" } } }), &json!({ "data": [] })).unwrap();
    assert_eq!(plan.title, "Hope");
}

#[test]
fn only_secure_addresses_are_fetched() {
    assert!(fetch::allowed("https://example.org/plan.json"));
    assert!(fetch::allowed("http://localhost:3000/plan"));
    assert!(!fetch::allowed("http://example.org/plan.json"));
    assert!(!fetch::allowed("file:///etc/passwd"));
}

#[test]
fn references_are_checked_against_the_book_list() {
    assert_eq!(references::canonical("jn 3:16").as_deref(), Some("John 3:16"));
    assert_eq!(references::canonical("Announcements"), None);
}

#[test]
fn credentials_round_trip_and_forget() {
    let dir = std::env::temp_dir().join(format!("palto-planning-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(Credentials::load(&dir).pair().is_none());
    Credentials { app_id: Some("a".into()), secret: Some("b".into()) }.save(&dir).unwrap();
    assert_eq!(Credentials::load(&dir).pair(), Some(("a", "b")));
    Credentials::forget(&dir).unwrap();
    Credentials::forget(&dir).unwrap();
    assert!(Credentials::load(&dir).pair().is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}
