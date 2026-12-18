use protocol::model::ItemContent;
use protocol::{DisplayMode, EngineSnapshot, SessionItemKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    Song,
    Scripture,
    Video,
    Slides,
    Camera,
    Logo,
    Black,
    Empty,
}

impl Look {
    pub const ALL: [Look; 8] = [Look::Song, Look::Scripture, Look::Video, Look::Slides, Look::Camera, Look::Logo, Look::Black, Look::Empty];

    pub fn of(snapshot: &EngineSnapshot) -> Look {
        let program = &snapshot.program_state;
        match program.display {
            DisplayMode::Black => return Look::Black,
            DisplayMode::Logo => return Look::Logo,
            DisplayMode::Clear | DisplayMode::Live => {}
        }
        let Some(live) = &snapshot.service else { return Look::Empty };
        let Some(id) = &program.active_item_id else { return Look::Empty };
        if program.cleared.slide && program.cleared.background {
            return Look::Empty;
        }
        let Some(item) = live.service.items.iter().find(|item| &item.id == id) else { return Look::Empty };
        match &item.content {
            ItemContent::Song(_) => Look::Song,
            ItemContent::Scripture { .. } => Look::Scripture,
            ItemContent::Capture { .. } => Look::Camera,
            ItemContent::Text { .. } | ItemContent::Presentation { .. } => Look::Slides,
            ItemContent::Header => Look::Empty,
            ItemContent::Media { .. } => match live.items.iter().find(|session| &session.id == id).map(|session| &session.kind) {
                Some(SessionItemKind::Video { .. }) => Look::Video,
                Some(SessionItemKind::Audio { .. }) | None => Look::Empty,
                Some(_) => Look::Slides,
            },
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Look::Song => "Song",
            Look::Scripture => "Scripture",
            Look::Video => "Video",
            Look::Slides => "Slides and images",
            Look::Camera => "Camera or screen",
            Look::Logo => "Logo",
            Look::Black => "Black",
            Look::Empty => "Nothing on air",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::model::{Service, ServiceItem};
    use protocol::{LiveService, SessionItem};
    use serde_json::json;

    fn item(id: &str, content: serde_json::Value) -> ServiceItem {
        serde_json::from_value(json!({ "id": id, "content": content })).unwrap()
    }

    fn session(id: &str, kind: SessionItemKind) -> SessionItem {
        SessionItem { id: id.into(), title: None, kind, song: None, background: None }
    }

    fn snapshot() -> EngineSnapshot {
        let items = vec![
            item("song", json!({ "kind": "song", "songId": "s1" })),
            item("verse", json!({ "kind": "scripture", "reference": "John 3:16", "translation": "KJV" })),
            item("clip", json!({ "kind": "media", "mediaId": "m1" })),
            item("photo", json!({ "kind": "media", "mediaId": "m2" })),
            item("words", json!({ "kind": "text", "steps": ["Welcome"] })),
            item("heading", json!({ "kind": "header" })),
        ];
        let live = vec![
            session("clip", SessionItemKind::Video { path: "a.mp4".into(), options: Default::default() }),
            session("photo", SessionItemKind::Image { path: "a.png".into(), options: Default::default() }),
        ];
        let service = Service { id: "x".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items };
        EngineSnapshot { service: Some(LiveService { service, items: live }), ..EngineSnapshot::default() }
    }

    fn on_air(id: &str) -> EngineSnapshot {
        let mut snapshot = snapshot();
        snapshot.program_state.active_item_id = Some(id.into());
        snapshot
    }

    #[test]
    fn what_is_on_air_decides_the_look() {
        let looks: Vec<_> = ["song", "verse", "clip", "photo", "words", "heading"].iter().map(|id| Look::of(&on_air(id))).collect();
        assert_eq!(looks, [Look::Song, Look::Scripture, Look::Video, Look::Slides, Look::Slides, Look::Empty]);
        assert_eq!(Look::of(&EngineSnapshot::default()), Look::Empty);
        assert_eq!(Look::of(&snapshot()), Look::Empty, "nothing cued yet");
    }

    #[test]
    fn black_and_logo_win_and_a_full_clear_is_empty() {
        let mut shown = on_air("song");
        shown.program_state.display = DisplayMode::Black;
        assert_eq!(Look::of(&shown), Look::Black);
        shown.program_state.display = DisplayMode::Logo;
        assert_eq!(Look::of(&shown), Look::Logo);
        shown.program_state.display = DisplayMode::Live;
        shown.program_state.cleared.slide = true;
        assert_eq!(Look::of(&shown), Look::Song, "clearing only the words keeps the background");
        shown.program_state.cleared.background = true;
        assert_eq!(Look::of(&shown), Look::Empty);
    }
}
