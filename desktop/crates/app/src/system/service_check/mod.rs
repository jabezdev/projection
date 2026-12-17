mod items;
mod machine;

use serde::Serialize;
use tauri::Manager;

pub use crate::system::check::Level;
use crate::commands::DataDir;
use crate::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub level: Level,
    pub area: String,
    pub text: String,
    pub next: Option<String>,
    pub item_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub service: Option<String>,
    pub problems: Vec<Finding>,
    pub passed: Vec<String>,
}

pub fn run(app: &tauri::AppHandle, full: bool) -> Check {
    let live = app.state::<AppState>().snapshot.read().ok().and_then(|snapshot| snapshot.service.clone());
    let mut problems = Vec::new();
    let mut passed = Vec::new();
    let title = live.as_ref().map(|live| live.service.title.clone());
    match &live {
        Some(live) => {
            let (found, ok) = items::check(live, &|path| std::path::Path::new(path).is_file());
            problems.extend(found);
            passed.extend(ok);
        }
        None => problems.push(Finding { level: Level::Fail, area: "This service".into(), text: "No service is loaded".into(), next: Some("Open a service from the service list at the top of the left column.".into()), item_id: None }),
    }
    let (found, ok) = machine::app_state(app);
    problems.extend(found);
    passed.extend(ok);
    if full {
        let (found, ok) = machine::computer(app, &app.state::<DataDir>().0);
        problems.extend(found);
        passed.extend(ok);
    }
    problems.sort_by_key(|finding| finding.level != Level::Fail);
    Check { service: title, problems, passed }
}
