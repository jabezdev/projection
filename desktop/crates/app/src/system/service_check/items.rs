use protocol::{LiveService, SessionItem, SessionItemKind, SHADER_PREFIX};

use super::{Finding, Level};

const SERVICE: &str = "This service";

fn name(item: &SessionItem) -> String {
    item.title.clone().filter(|title| !title.trim().is_empty()).unwrap_or_else(|| "An untitled item".into())
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn files(item: &SessionItem) -> Vec<&str> {
    let mut paths: Vec<&str> = item.background.as_deref().filter(|path| !path.starts_with(SHADER_PREFIX)).into_iter().collect();
    match &item.kind {
        SessionItemKind::Image { path, .. } | SessionItemKind::Video { path, .. } | SessionItemKind::Audio { path, .. } => paths.push(path),
        SessionItemKind::Presentation { path, slides, .. } => {
            paths.push(path);
            paths.extend(slides.iter().map(String::as_str));
        }
        SessionItemKind::Text { .. } | SessionItemKind::Capture { .. } | SessionItemKind::Section {} => {}
    }
    paths.retain(|path| !path.is_empty());
    paths
}

fn problem(level: Level, text: String, next: &str, item: &SessionItem) -> Finding {
    Finding { level, area: SERVICE.into(), text, next: Some(next.into()), item_id: Some(item.id.clone()) }
}

pub fn check(live: &LiveService, exists: &dyn Fn(&str) -> bool) -> (Vec<Finding>, Vec<String>) {
    let mut found = Vec::new();
    let cueable: Vec<&SessionItem> = live.items.iter().filter(|item| item.kind.is_cueable()).collect();
    if cueable.is_empty() {
        found.push(Finding { level: Level::Fail, area: SERVICE.into(), text: "The service has nothing to show".into(), next: Some("Add songs, Bible passages or media with Add item.".into()), item_id: None });
    }
    let mut missing = 0;
    for item in &live.items {
        for path in files(item).into_iter().filter(|path| !exists(path)) {
            missing += 1;
            found.push(problem(Level::Fail, format!("\u{201c}{}\u{201d} is missing the file {}", name(item), file_name(path)), "Put the file back, or choose the media again in the item. Library, Missing media can search a folder for it.", item));
        }
        match &item.kind {
            SessionItemKind::Text { steps, .. } if steps.iter().all(|step| step.trim().is_empty()) => {
                found.push(problem(Level::Warn, format!("\u{201c}{}\u{201d} has no words to show", name(item)), "Open the item and add the words, or remove it from the service.", item));
            }
            SessionItemKind::Presentation { slides, .. } if slides.is_empty() => {
                found.push(problem(Level::Warn, format!("\u{201c}{}\u{201d} has no slides", name(item)), "Open the item and add slides, or remove it from the service.", item));
            }
            _ => {}
        }
    }
    if live.service.ended_at_ms.is_some() {
        found.push(Finding { level: Level::Warn, area: SERVICE.into(), text: "This service is marked as ended".into(), next: Some("Load or create the service for the coming Sunday.".into()), item_id: None });
    }
    let mut passed = vec![format!("{} items in the schedule", cueable.len())];
    if missing == 0 {
        passed.push("Every media file is where the service expects it".into());
    }
    (found, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::model::Service;
    use protocol::VideoOptions;

    fn item(id: &str, title: &str, kind: SessionItemKind) -> SessionItem {
        SessionItem { id: id.into(), title: Some(title.into()), kind, song: None, background: None }
    }

    fn live(items: Vec<SessionItem>) -> LiveService {
        LiveService { service: Service { id: "1".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() }, items }
    }

    #[test]
    fn a_ready_service_has_no_problems() {
        let video = item("1", "Welcome", SessionItemKind::Video { path: "/media/welcome.mp4".into(), options: VideoOptions::default() });
        let (found, passed) = check(&live(vec![video]), &|_| true);
        assert!(found.is_empty());
        assert!(passed.iter().any(|line| line.contains("Every media file")));
    }

    #[test]
    fn a_missing_file_is_named_with_the_item_and_where_to_fix_it() {
        let mut song = item("2", "Amazing Grace", SessionItemKind::text(vec!["Amazing grace".into()]));
        song.background = Some("C:\\Media\\loop.mp4".into());
        let (found, _) = check(&live(vec![song]), &|_| false);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].level, Level::Fail);
        assert!(found[0].text.contains("Amazing Grace") && found[0].text.contains("loop.mp4"));
        assert_eq!(found[0].item_id.as_deref(), Some("2"));
    }

    #[test]
    fn built_in_shader_backgrounds_are_not_files() {
        let mut song = item("2", "Song", SessionItemKind::text(vec!["Words".into()]));
        song.background = Some(format!("{SHADER_PREFIX}aurora"));
        assert!(check(&live(vec![song]), &|_| false).0.is_empty());
    }

    #[test]
    fn items_without_words_or_slides_are_warned_about() {
        let items = vec![
            item("1", "Empty song", SessionItemKind::text(vec!["  ".into()])),
            item("2", "Deck", SessionItemKind::Presentation { path: "deck.pdf".into(), slides: Vec::new(), sections: Vec::new() }),
        ];
        let (found, _) = check(&live(items), &|_| true);
        assert_eq!(found.iter().filter(|f| f.level == Level::Warn).count(), 2);
    }

    #[test]
    fn an_empty_service_fails_and_an_ended_one_warns() {
        let mut service = live(vec![item("1", "Part", SessionItemKind::Section {})]);
        service.service.ended_at_ms = Some(5);
        let (found, _) = check(&service, &|_| true);
        assert!(found.iter().any(|f| f.level == Level::Fail && f.text.contains("nothing to show")));
        assert!(found.iter().any(|f| f.text.contains("marked as ended")));
    }
}
