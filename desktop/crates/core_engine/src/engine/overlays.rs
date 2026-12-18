use protocol::{
    estimated_ticker_duration_ms, ActiveAnnouncement, ActiveAudienceMessage, ActiveProp, AnnouncementControl,
    AudienceMessageRequest, MessageStyle, OutputKind, OverlayTargets, MAIN_AUDIENCE, MAX_ACTIVE_ANNOUNCEMENTS,
    MAX_ACTIVE_PROPS, MAX_AUDIENCE_QUEUE,
};

use super::*;

impl Engine {
    pub(super) fn show_audience_message(&mut self, mut request: AudienceMessageRequest, immediate: bool, ports: &mut Ports) {
        request.text = request.text.trim().to_string();
        if request.text.is_empty() {
            return;
        }
        if request.id.trim().is_empty() {
            request.id = format!("msg-{}", ports.now_ms);
        }
        self.unclear_messages(ports);
        let program = &mut self.state.program_state;
        if immediate || program.audience_message.is_none() {
            program.audience_message = Some(activate_message(request, ports.now_ms));
        } else if program.audience_queue.len() < MAX_AUDIENCE_QUEUE {
            program.audience_queue.push(request);
        }
    }

    pub(super) fn dismiss_audience_message(&mut self, now_ms: i64) {
        let program = &mut self.state.program_state;
        if program.audience_queue.is_empty() {
            program.audience_message = None;
        } else {
            let next = program.audience_queue.remove(0);
            program.audience_message = Some(activate_message(next, now_ms));
        }
    }

    pub(super) fn remove_queued_message(&mut self, id: &str) {
        self.state.program_state.audience_queue.retain(|item| item.id != id);
    }

    pub(super) fn clear_audience_queue(&mut self) {
        self.state.program_state.audience_queue.clear();
    }

    pub(super) fn set_prop_active(&mut self, prop_id: String, active: bool, locked: bool, auto_clear_ms: Option<u64>, ports: &mut Ports) {
        if prop_id.trim().is_empty() {
            return;
        }
        if !active {
            self.state.program_state.active_props.retain(|prop| prop.prop_id != prop_id);
            return;
        }
        self.unclear_overlays(ports);
        let expires_at_ms = auto_clear_ms.filter(|ms| *ms > 0).map(|ms| ports.now_ms + ms as i64);
        let active_prop = ActiveProp { prop_id: prop_id.clone(), locked, started_at_ms: ports.now_ms, expires_at_ms };
        let props = &mut self.state.program_state.active_props;
        if let Some(existing) = props.iter_mut().find(|p| p.prop_id == prop_id) {
            *existing = active_prop;
        } else if props.len() < MAX_ACTIVE_PROPS {
            props.push(active_prop);
        }
    }

    pub(super) fn clear_props(&mut self, include_locked: bool) {
        if include_locked {
            self.state.program_state.active_props.clear();
        } else {
            self.state.program_state.active_props.retain(|prop| prop.locked);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn start_announcement(
        &mut self,
        loop_id: String,
        slide_count: usize,
        interval_ms: u64,
        slide_durations_ms: Vec<u64>,
        shuffle: bool,
        stop_on_cue: bool,
        targets: OverlayTargets,
        ports: &mut Ports,
    ) {
        if loop_id.trim().is_empty() || slide_count == 0 {
            self.state.program_state.announcements.retain(|a| a.loop_id != loop_id);
            return;
        }
        self.unclear_overlays(ports);
        let interval_ms = interval_ms.max(1000);
        let mut active = ActiveAnnouncement {
            loop_id: loop_id.clone(),
            slide_index: 0,
            slide_count,
            playing: true,
            interval_ms,
            slide_durations_ms,
            next_advance_at_ms: None,
            shuffle,
            stop_on_cue,
            targets,
        };
        active.next_advance_at_ms = Some(ports.now_ms + active.current_duration_ms() as i64);
        let list = &mut self.state.program_state.announcements;
        if let Some(existing) = list.iter_mut().find(|a| a.loop_id == loop_id) {
            *existing = active;
        } else if list.len() < MAX_ACTIVE_ANNOUNCEMENTS {
            list.push(active);
        }
    }

    pub(super) fn announcement_action(&mut self, loop_id: &str, action: AnnouncementControl, now_ms: i64) {
        let list = &mut self.state.program_state.announcements;
        if matches!(action, AnnouncementControl::Stop) {
            list.retain(|a| a.loop_id != loop_id);
            return;
        }
        let Some(active) = list.iter_mut().find(|a| a.loop_id == loop_id) else {
            return;
        };
        if active.slide_count == 0 {
            return;
        }
        match action {
            AnnouncementControl::Pause => {
                active.playing = false;
                active.next_advance_at_ms = None;
            }
            AnnouncementControl::Resume => {
                active.playing = true;
                active.next_advance_at_ms = Some(now_ms + active.current_duration_ms() as i64);
            }
            AnnouncementControl::Next => {
                active.slide_index = next_slide_index(active, now_ms);
                if active.playing {
                    active.next_advance_at_ms = Some(now_ms + active.current_duration_ms() as i64);
                }
            }
            AnnouncementControl::Prev => {
                active.slide_index = if active.slide_index == 0 { active.slide_count - 1 } else { active.slide_index - 1 };
                if active.playing {
                    active.next_advance_at_ms = Some(now_ms + active.current_duration_ms() as i64);
                }
            }
            AnnouncementControl::Jump { index } => {
                active.slide_index = index.min(active.slide_count - 1);
                if active.playing {
                    active.next_advance_at_ms = Some(now_ms + active.current_duration_ms() as i64);
                }
            }
            AnnouncementControl::Stop => {}
        }
    }

    pub(super) fn stop_cue_announcements(&mut self) {
        self.state.program_state.announcements.retain(|a| !(a.stop_on_cue && a.targets.includes_id(MAIN_AUDIENCE, OutputKind::Audience)));
    }

    pub(super) fn overlays_due(&self, now_ms: i64) -> bool {
        let program = &self.state.program_state;
        let msg_due = program.audience_message.as_ref().is_some_and(|m| m.expires_at_ms.is_some_and(|at| now_ms >= at));
        let prop_due = program.active_props.iter().any(|p| p.expires_at_ms.is_some_and(|at| now_ms >= at));
        let ann_due = program.announcements.iter().any(|a| a.playing && a.next_advance_at_ms.is_some_and(|at| now_ms >= at));
        msg_due || prop_due || ann_due
    }

    pub(super) fn tick_overlays(&mut self, now_ms: i64) {
        let expired_msg = self.state.program_state.audience_message.as_ref().is_some_and(|m| m.expires_at_ms.is_some_and(|at| now_ms >= at));
        if expired_msg {
            self.dismiss_audience_message(now_ms);
        }
        self.state.program_state.active_props.retain(|p| p.expires_at_ms.is_none_or(|at| now_ms < at));
        for ann in &mut self.state.program_state.announcements {
            if ann.playing && ann.next_advance_at_ms.is_some_and(|at| now_ms >= at) && ann.slide_count > 0 {
                ann.slide_index = next_slide_index(ann, now_ms);
                ann.next_advance_at_ms = Some(now_ms + ann.current_duration_ms() as i64);
            }
        }
    }
}

fn activate_message(request: AudienceMessageRequest, now_ms: i64) -> ActiveAudienceMessage {
    let duration_ms = if request.style == MessageStyle::Ticker && request.duration_ms == 0 {
        estimated_ticker_duration_ms(&request.text, request.ticker_passes, request.ticker_speed)
    } else if request.duration_ms > 0 {
        Some(request.duration_ms)
    } else {
        None
    };
    ActiveAudienceMessage {
        id: request.id,
        text: request.text,
        style: request.style,
        position: request.position,
        severity: request.severity,
        started_at_ms: now_ms,
        expires_at_ms: duration_ms.map(|ms| now_ms + ms as i64),
        ticker_passes: request.ticker_passes,
        ticker_speed: request.ticker_speed.clamp(40, 400),
        targets: request.targets,
    }
}

fn next_slide_index(active: &ActiveAnnouncement, now_ms: i64) -> usize {
    if active.slide_count <= 1 {
        return 0;
    }
    if !active.shuffle {
        return (active.slide_index + 1) % active.slide_count;
    }
    let seed = (now_ms as u64)
        .wrapping_mul(6364136223846793005)
        .wrapping_add(active.slide_index as u64 * 1442695040888963407 + 1);
    let candidate = (seed >> 16) as usize % (active.slide_count - 1);
    if candidate >= active.slide_index { candidate + 1 } else { candidate }
}
