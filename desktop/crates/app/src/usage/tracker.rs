use persistence::UsageRecord;
use protocol::{DisplayMode, EngineSnapshot, SessionItemKind};

pub const SHOWN_LONG_ENOUGH_MS: i64 = 15_000;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Pending {
    record: UsageRecord,
    noted: bool,
}

#[derive(Default)]
pub struct Tracker {
    pending: Option<Pending>,
}

impl Tracker {
    pub fn observe(&mut self, snapshot: &EngineSnapshot, now_ms: i64) -> Option<UsageRecord> {
        let on_air = on_air(snapshot, now_ms);
        let same = match (&self.pending, &on_air) {
            (Some(pending), Some(now)) => pending.record.service_id == now.service_id && pending.record.song_id == now.song_id,
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.pending = on_air.map(|record| Pending { record, noted: false });
        }
        let pending = self.pending.as_mut()?;
        if pending.noted || now_ms - pending.record.at_ms < SHOWN_LONG_ENOUGH_MS {
            return None;
        }
        pending.noted = true;
        Some(pending.record.clone())
    }

    pub fn forget(&mut self) {
        self.pending = None;
    }
}

fn on_air(snapshot: &EngineSnapshot, now_ms: i64) -> Option<UsageRecord> {
    let program = &snapshot.program_state;
    if program.display != DisplayMode::Live || program.cleared.slide || program.active_step_index.is_none() {
        return None;
    }
    let service = snapshot.service.as_ref()?;
    let item = service.item(program.active_item_id.as_deref()?)?;
    let song = item.song.as_ref()?;
    if !matches!(item.kind, SessionItemKind::Text { .. }) {
        return None;
    }
    Some(UsageRecord {
        service_id: service.id().to_string(),
        service_title: service.service.title.clone(),
        song_id: song.song_id.clone(),
        title: song.title.clone(),
        ccli: song.credits.ccli.clone().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
        at_ms: now_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::model::{Credits, Service};
    use protocol::{LiveService, LiveSong, ProgramState, SessionItem};

    fn snapshot(song_id: &str, display: DisplayMode) -> EngineSnapshot {
        let credits = Credits { ccli: Some(" 22025 ".into()), ..Credits::default() };
        let song = LiveSong { song_id: song_id.into(), version_id: "v".into(), sections: Vec::new(), title: song_id.into(), credits, cues: Vec::new(), look: None };
        let item = SessionItem { id: "i".into(), title: None, kind: SessionItemKind::text(vec!["a".into()]), song: Some(song), background: None };
        let service = Service { id: "svc".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() };
        EngineSnapshot {
            service: Some(LiveService { service, items: vec![item] }),
            program_state: ProgramState { display, active_item_id: Some("i".into()), active_step_index: Some(0), ..Default::default() },
            ..Default::default()
        }
    }

    #[test]
    fn a_song_is_noted_once_it_has_been_on_air_long_enough() {
        let mut tracker = Tracker::default();
        let live = snapshot("grace", DisplayMode::Live);
        assert!(tracker.observe(&live, 1_000).is_none());
        assert!(tracker.observe(&live, 1_000 + SHOWN_LONG_ENOUGH_MS - 1).is_none());
        let record = tracker.observe(&live, 1_000 + SHOWN_LONG_ENOUGH_MS).unwrap();
        assert_eq!((record.song_id.as_str(), record.ccli.as_deref(), record.at_ms, record.service_title.as_str()), ("grace", Some("22025"), 1_000, "Sunday"));
        assert!(tracker.observe(&live, 100_000).is_none(), "noted once per stay on air");
    }

    #[test]
    fn a_quick_click_through_is_not_a_use() {
        let mut tracker = Tracker::default();
        assert!(tracker.observe(&snapshot("wrong", DisplayMode::Live), 0).is_none());
        assert!(tracker.observe(&snapshot("grace", DisplayMode::Live), 5_000).is_none());
        assert!(tracker.observe(&snapshot("grace", DisplayMode::Live), 5_000 + SHOWN_LONG_ENOUGH_MS).unwrap().song_id == "grace");
    }

    #[test]
    fn black_and_cleared_screens_do_not_count() {
        let mut tracker = Tracker::default();
        assert!(tracker.observe(&snapshot("grace", DisplayMode::Black), 0).is_none());
        assert!(tracker.observe(&snapshot("grace", DisplayMode::Black), 60_000).is_none());
        let mut cleared = snapshot("grace", DisplayMode::Live);
        cleared.program_state.cleared.slide = true;
        assert!(tracker.observe(&cleared, 120_000).is_none());
    }

    #[test]
    fn going_to_black_and_back_starts_the_wait_again() {
        let mut tracker = Tracker::default();
        let live = snapshot("grace", DisplayMode::Live);
        tracker.observe(&live, 0);
        tracker.observe(&snapshot("grace", DisplayMode::Black), 10_000);
        assert!(tracker.observe(&live, 11_000).is_none());
        assert!(tracker.observe(&live, 11_000 + SHOWN_LONG_ENOUGH_MS).is_some());
    }

    #[test]
    fn forgetting_drops_the_song_being_watched() {
        let mut tracker = Tracker::default();
        let live = snapshot("grace", DisplayMode::Live);
        tracker.observe(&live, 0);
        tracker.forget();
        assert!(tracker.observe(&live, SHOWN_LONG_ENOUGH_MS).is_none());
    }
}
