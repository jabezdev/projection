use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeAction {
    Logs,
    Projection,
    Controls,
    System,
}

#[derive(Clone, Serialize)]
pub struct StartupNotice {
    pub title: String,
    pub detail: String,
    pub next: String,
    pub action: Option<NoticeAction>,
}

impl StartupNotice {
    pub fn new(title: impl Into<String>, detail: impl Into<String>, next: impl Into<String>) -> Self {
        Self { title: title.into(), detail: detail.into(), next: next.into(), action: None }
    }

    pub fn with(mut self, action: NoticeAction) -> Self {
        self.action = Some(action);
        self
    }
}
