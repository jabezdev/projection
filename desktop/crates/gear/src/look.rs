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
