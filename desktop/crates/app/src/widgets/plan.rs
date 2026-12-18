use std::collections::HashMap;

use protocol::model::{Widget, WidgetCache};

pub const FEED_TTL_MS: i64 = 15 * 60_000;
pub const WEATHER_TTL_MS: i64 = 30 * 60_000;
pub const RETRY_MS: i64 = 2 * 60_000;

pub fn ttl(widget: &Widget) -> i64 {
    match widget {
        Widget::Weather { .. } => WEATHER_TTL_MS,
        _ => FEED_TTL_MS,
    }
}

pub fn due<'a>(widgets: &'a [Widget], cached: impl Fn(&str) -> Option<WidgetCache>, tried: &HashMap<String, i64>, now_ms: i64) -> Vec<(String, &'a Widget)> {
    let mut seen = Vec::new();
    for widget in widgets {
        let Some(key) = widget.cache_key().filter(|_| widget.is_online()) else { continue };
        if seen.iter().any(|(k, _): &(String, &Widget)| *k == key) {
            continue;
        }
        let fresh = cached(&key).is_some_and(|c| now_ms - c.at_ms < ttl(widget));
        let waiting = tried.get(&key).is_some_and(|at| now_ms - at < RETRY_MS);
        if !fresh && !waiting {
            seen.push((key, widget));
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(url: &str) -> Widget {
        Widget::Feed { url: url.into(), count: 5 }
    }

    #[test]
    fn only_stale_online_widgets_are_fetched_once_each() {
        let widgets = vec![feed("https://a.test"), feed("https://a.test"), feed("https://b.test"), Widget::Quiz { questions: Vec::new() }, feed("")];
        let fresh_key = widgets[2].cache_key().unwrap();
        let cached = |key: &str| (key == fresh_key).then(|| WidgetCache { at_ms: 1_000_000, steps: vec!["x".into()] });
        let due = due(&widgets, cached, &HashMap::new(), 1_000_000 + 60_000);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].0, widgets[0].cache_key().unwrap());
    }

    #[test]
    fn a_failed_fetch_waits_before_trying_again() {
        let widgets = vec![feed("https://a.test")];
        let key = widgets[0].cache_key().unwrap();
        let tried = HashMap::from([(key, 10_000)]);
        assert!(due(&widgets, |_| None, &tried, 10_000 + RETRY_MS - 1).is_empty());
        assert_eq!(due(&widgets, |_| None, &tried, 10_000 + RETRY_MS).len(), 1);
    }

    #[test]
    fn old_values_are_stale_after_their_lifetime() {
        let widgets = vec![feed("https://a.test")];
        let old = WidgetCache { at_ms: 0, steps: vec!["x".into()] };
        assert_eq!(due(&widgets, |_| Some(old.clone()), &HashMap::new(), FEED_TTL_MS).len(), 1);
        assert!(due(&widgets, |_| Some(old.clone()), &HashMap::new(), FEED_TTL_MS - 1).is_empty());
    }
}
