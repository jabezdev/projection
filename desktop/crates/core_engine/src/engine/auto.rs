use protocol::model::{ItemContent, ItemTiming};
use protocol::{EngineCommand, EngineEvent, LiveService, ScheduledStart, SessionItemKind};

use super::navigation::navigation_target;
use super::selection::next_cueable;
use super::*;

const LATE_START_MS: i64 = 60_000;
const MAX_STARTS: usize = 64;

pub(super) fn timing_of<'a>(service: &'a LiveService, id: &str) -> Option<&'a ItemTiming> {
    service.service.items.iter().find(|item| item.id == id)?.timing.as_ref()
}

fn section_of<'a>(service: &'a LiveService, id: &str) -> Option<(usize, &'a protocol::model::ServiceItem)> {
    let items = &service.service.items;
    let at = items.iter().position(|item| item.id == id)?;
    items[..at].iter().enumerate().rev().find(|(_, item)| matches!(item.content, ItemContent::Header))
}

fn hold_ms(service: &LiveService, id: &str) -> Option<u64> {
    let item = service.item(id)?;
    if matches!(item.kind, SessionItemKind::Video { .. } | SessionItemKind::Audio { .. } | SessionItemKind::Section {}) {
        return None;
    }
    let seconds = timing_of(service, id)
        .and_then(|t| t.advance_s)
        .or_else(|| section_of(service, id).and_then(|(_, header)| header.timing.as_ref()?.advance_s))
        .filter(|&s| s > 0);
    match (seconds, &item.kind) {
        (Some(s), _) => Some(u64::from(s) * 1000),
        (None, SessionItemKind::Image { options, .. }) => options.advance_ms,
        _ => None,
    }
}

fn end_delay_ms(service: &LiveService, id: &str) -> Option<u64> {
    if let Some(seconds) = timing_of(service, id).and_then(|t| t.advance_s) {
        return Some(u64::from(seconds) * 1000);
    }
    section_of(service, id).and_then(|(_, header)| header.timing.as_ref()?.advance_s).map(|_| 0)
}

fn first_in_section(service: &LiveService, header_at: usize) -> Option<String> {
    let header_id = service.service.items[header_at].id.as_str();
    let start = service.items.iter().position(|item| item.id == header_id)? + 1;
    next_cueable(&service.items, start).map(|i| service.items[i].id.clone())
}

impl Engine {
    pub(super) fn arm_hold(&mut self, now_ms: i64) {
        let program = &self.state.program_state;
        let at = match (&self.state.service, program.active_item_id.as_deref()) {
            (Some(service), Some(id)) if !program.timers_held => hold_ms(service, id).map(|ms| now_ms + ms as i64),
            _ => None,
        };
        self.state.program_state.advance_at_ms = at;
    }

    pub(super) fn arm_after_media(&mut self, ended_item: &str, now_ms: i64) {
        let program = &self.state.program_state;
        if program.timers_held || program.active_item_id.as_deref() != Some(ended_item) {
            return;
        }
        let delay = self.state.service.as_ref().and_then(|service| end_delay_ms(service, ended_item));
        if let Some(delay) = delay {
            self.state.program_state.advance_at_ms = Some(now_ms + delay as i64);
        }
    }

    pub(super) fn set_timers_held(&mut self, held: bool, now_ms: i64) {
        self.state.program_state.timers_held = held;
        self.arm_hold(now_ms);
    }

    pub(super) fn set_starts(&mut self, mut starts: Vec<ScheduledStart>) {
        starts.sort_by_key(|s| s.at_ms);
        starts.dedup();
        starts.truncate(MAX_STARTS);
        self.state.program_state.starts = starts;
    }

    pub(super) fn timers_due(&self, now_ms: i64) -> bool {
        let program = &self.state.program_state;
        !program.timers_held && (program.advance_at_ms.is_some_and(|at| now_ms >= at) || program.starts.iter().any(|s| now_ms >= s.at_ms))
    }

    pub(super) fn run_timers(&mut self, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        let now = ports.now_ms;
        let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.state.program_state.starts).into_iter().partition(|s| now >= s.at_ms);
        self.state.program_state.starts = waiting;
        if let Some(start) = due.into_iter().find(|s| now - s.at_ms <= LATE_START_MS) {
            self.apply(EngineCommand::GoToItem { item_id: start.item_id }, ports, errors);
            return;
        }
        if !self.state.program_state.advance_at_ms.is_some_and(|at| now >= at) {
            return;
        }
        self.state.program_state.advance_at_ms = None;
        if let Some((item, step)) = self.timed_target() {
            self.select(Some(item), step, false, ports, errors);
        }
        self.arm_hold(now);
    }

    fn timed_target(&self) -> Option<(String, Option<u32>)> {
        let service = self.state.service.as_ref()?;
        let program = &self.state.program_state;
        let current = program.active_item_id.clone()?;
        let (next, step) = navigation_target(service, program, &EngineCommand::Next);
        let moved = (next.clone(), step) != (Some(current.clone()), program.active_step_index);
        let leaves = next.as_deref() != Some(current.as_str());
        if moved && !leaves {
            return next.map(|id| (id, step));
        }
        if timing_of(service, &current).is_some_and(|t| t.repeat) {
            return Some((current, None));
        }
        let target = next.filter(|_| moved);
        if let Some((at, _)) = section_of(service, &current).filter(|(_, header)| header.timing.as_ref().is_some_and(|t| t.repeat)) {
            let stays = target.as_deref().is_some_and(|id| section_of(service, id).is_some_and(|(other, _)| other == at));
            if !stays {
                return first_in_section(service, at).map(|id| (id, None));
            }
        }
        target.map(|id| (id, None))
    }
}
