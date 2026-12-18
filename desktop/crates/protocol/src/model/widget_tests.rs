use super::*;

fn question(prompt: &str, choices: &[&str], answer: Option<u32>) -> QuizQuestion {
    QuizQuestion { prompt: prompt.into(), choices: choices.iter().map(|c| c.to_string()).collect(), answer }
}

#[test]
fn a_quiz_asks_then_reveals_each_answer() {
    let widget = Widget::Quiz { questions: vec![question("Who built the ark?", &["Moses", "Noah"], Some(1)), question("Name a fruit of the Spirit", &[], None)] };
    let steps = widget.steps(None);
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0], "Question 1 of 2\n\nWho built the ark?\n\nA. Moses\nB. Noah");
    assert_eq!(steps[1], "Answer\n\nB. Noah");
    assert_eq!(steps[2], "Question 2 of 2\n\nName a fruit of the Spirit");
}

#[test]
fn an_answer_that_points_nowhere_is_not_revealed() {
    let widget = Widget::Quiz { questions: vec![question("Q", &["a"], Some(5))] };
    assert_eq!(widget.steps(None).len(), 1);
}

#[test]
fn giving_shows_the_link_without_its_scheme() {
    let widget = Widget::Giving { label: "Give online".into(), url: "https://example.org/give/".into(), note: Some("Thank you".into()) };
    assert_eq!(widget.steps(None), ["Give online\n\nexample.org/give\n\nThank you"]);
    let bare = Widget::Giving { label: String::new(), url: "give.example".into(), note: None };
    assert_eq!(bare.steps(None), ["give.example"]);
}

#[test]
fn online_widgets_show_the_last_good_value_or_wait() {
    let feed = Widget::Feed { url: "https://news.example/rss".into(), count: 3 };
    assert_eq!(feed.steps(None), [WAITING]);
    let cache = WidgetCache { at_ms: 5, steps: vec!["Headline".into()] };
    assert_eq!(feed.steps(Some(&cache)), ["Headline"]);
    assert_eq!(feed.steps(Some(&WidgetCache { at_ms: 6, steps: Vec::new() })), [WAITING]);
}

#[test]
fn cache_keys_follow_what_changes_the_fetch() {
    let a = Widget::Weather { place: " Manila ".into(), days: 3, fahrenheit: false };
    let b = Widget::Weather { place: "manila".into(), days: 3, fahrenheit: true };
    assert_ne!(a.cache_key(), b.cache_key());
    assert_eq!(a.cache_key().as_deref(), Some("widget:weather:manila:3:false"));
    assert_eq!(Widget::Weather { place: String::new(), days: 3, fahrenheit: false }.cache_key(), None);
    assert_eq!(Widget::Quiz { questions: Vec::new() }.cache_key(), None);
}

#[test]
fn a_widget_round_trips_with_defaults_for_missing_fields() {
    let widget: Widget = serde_json::from_str(r#"{"type":"feed","url":"https://x.test/f"}"#).unwrap();
    assert_eq!(widget, Widget::Feed { url: "https://x.test/f".into(), count: FEED_COUNT });
    let item = ItemContent::Widget { widget };
    let json = serde_json::to_string(&item).unwrap();
    assert!(json.starts_with(r#"{"kind":"widget","widget":{"type":"feed""#));
    assert_eq!(serde_json::from_str::<ItemContent>(&json).unwrap(), item);
}

#[test]
fn titles_name_the_place_or_site() {
    assert_eq!(Widget::Weather { place: "Cebu".into(), days: 1, fahrenheit: false }.default_title(), "Weather: Cebu");
    assert_eq!(Widget::Feed { url: "https://www.news.example/a/b".into(), count: 5 }.default_title(), "News: news.example");
    assert_eq!(Widget::Quiz { questions: Vec::new() }.default_title(), "Quiz");
}
