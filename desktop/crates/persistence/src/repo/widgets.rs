use anyhow::Result;
use protocol::model::WidgetCache;

use super::Repository;

impl Repository {
    pub fn widget_cache(&self, key: &str) -> Option<WidgetCache> {
        let body = self.meta(key).ok().flatten()?;
        serde_json::from_str(&body).ok()
    }

    pub fn set_widget_cache(&self, key: &str, cache: &WidgetCache) -> Result<()> {
        self.set_meta(key, &serde_json::to_string(cache)?)
    }
}

#[cfg(test)]
mod tests {
    use protocol::model::{ItemContent, Widget, WidgetCache, WAITING};
    use protocol::SessionItemKind;

    use super::super::tests::{item, service};
    use super::Repository;

    fn first_steps(repo: &Repository, widget: &Widget) -> Vec<String> {
        let service = service("Sunday", 0, vec![item(ItemContent::Widget { widget: widget.clone() })]);
        let live = repo.resolve_service(&service).unwrap();
        let SessionItemKind::Text { steps, .. } = &live.items[0].kind else { panic!("text slides") };
        steps.clone()
    }

    #[test]
    fn a_feed_shows_the_last_good_update_and_never_waits_on_the_network() {
        let repo = Repository::new(":memory:").unwrap();
        let widget = Widget::Feed { url: "https://news.example/rss".into(), count: 5 };
        assert_eq!(first_steps(&repo, &widget), [WAITING]);
        let key = widget.cache_key().unwrap();
        repo.set_widget_cache(&key, &WidgetCache { at_ms: 1, steps: vec!["Rain expected".into()] }).unwrap();
        assert_eq!(first_steps(&repo, &widget), ["Rain expected"]);
        repo.set_meta(&key, "not json").unwrap();
        assert_eq!(first_steps(&repo, &widget), [WAITING], "a damaged cache is ignored");
    }

    #[test]
    fn a_giving_link_resolves_without_a_cache() {
        let repo = Repository::new(":memory:").unwrap();
        let widget = Widget::Giving { label: "Give".into(), url: "https://give.example".into(), note: None };
        assert_eq!(first_steps(&repo, &widget), ["Give\n\ngive.example"]);
    }
}
