use protocol::{
    Background, DisplayMode, EngineCommand, EngineEvent,
    MediaAction, MediaDirective, LiveService, MusicSource, PlaybackPhase, SessionId, StageTimer, TimerAction,
};

use super::layers::CLEAR;
use super::*;

impl Engine {
    pub(super) fn apply(&mut self, cmd: EngineCommand, ports: &mut Ports, errors: &mut Vec<EngineEvent>) -> bool {
        let program = &mut self.state.program_state;
        match cmd {
            EngineCommand::SetAutoplay { enabled } => {
                self.autoplay = enabled;
                return false;
            }
            EngineCommand::SetDisplay { display: DisplayMode::Black } => {
                program.display = DisplayMode::Live;
                self.resuspend(ports);
                self.show_black(ports);
            }
            EngineCommand::SetDisplay { display } => {
                program.display = display;
                self.resuspend(ports);
            }
            EngineCommand::ClearLayer { layer } => self.clear_layer(layer, ports),
            EngineCommand::ClearAll => self.toggle_preset(CLEAR, ports),
            EngineCommand::ToggleBlack => self.toggle_black(ports),
            EngineCommand::RestoreClears => self.restore_clears(ports),
            EngineCommand::SetFrozen { frozen } => self.set_frozen(frozen, ports),
            EngineCommand::Media { session_id, action } => self.media(session_id, action, ports, errors),
            EngineCommand::Play | EngineCommand::Pause | EngineCommand::Stop | EngineCommand::Seek { .. } => {
                unreachable!("normalized to EngineCommand::Media")
            }
            EngineCommand::SetActiveText { text } => {
                program.active_step_index = None;
                program.output_sub_step = 0;
                program.active_text = text;
                program.active_parallel.clear();
                program.active_caption.clear();
            }
            EngineCommand::StepSubSlide { delta } => {
                program.output_sub_step = program.output_sub_step.saturating_add_signed(delta);
            }
            EngineCommand::SetStageMessage { text } => program.stage.message = text.trim().to_string(),
            EngineCommand::StageTimer { action } => program.stage.timer = stage_timer(program.stage.timer, action, ports.now_ms),
            EngineCommand::SetBackground { path } => {
                let background = Background { kind: background_kind(&path), path };
                self.show_background(Some(background), ports, errors);
            }

            EngineCommand::LoadService { service_id } => match ports.store.load_service(&service_id) {
                Ok(service) => {
                    self.state.service = Some(service);
                    self.song_background = None;
                    self.select(None, None, true, ports, errors);
                    return true;
                }
                Err(e) => errors.push(error("service", format!("Failed to load service {service_id}: {e:#}"))),
            },
            EngineCommand::SaveService { service } => {
                let saved = ports.store.save_service(&service);
                return self.replace_service(saved, &service.id, ports, errors);
            }
            EngineCommand::StepServiceHistory { service_id, redo, request } => match ports.store.step_service(&service_id, redo, request) {
                Ok(Some(live)) => return self.replace_service(Ok(live), &service_id, ports, errors),
                Ok(None) => {}
                Err(e) => errors.push(error("service", format!("Failed to {} service {service_id}: {e:#}", if redo { "redo" } else { "undo" }))),
            },
            EngineCommand::SaveTheme { theme } => self.save_theme(theme),
            EngineCommand::DeleteTheme { theme_id } => self.delete_theme(&theme_id),
            EngineCommand::ShowEmphasis { item_id, cue_id } => self.show_emphasis(&item_id, &cue_id, ports),
            EngineCommand::HideEmphasis => self.hide_emphasis(ports.now_ms),
            EngineCommand::PlayMusic { source } => self.play_music(source, ports, errors),
            EngineCommand::CloseMusic => self.close_music(ports),
            EngineCommand::ShowAudienceMessage { message, immediate } => self.show_audience_message(message, immediate, ports),
            EngineCommand::DismissAudienceMessage => self.dismiss_audience_message(ports.now_ms),
            EngineCommand::RemoveQueuedMessage { id } => self.remove_queued_message(&id),
            EngineCommand::ClearAudienceQueue => self.clear_audience_queue(),
            EngineCommand::SetPropActive { prop_id, active, locked, auto_clear_ms } => self.set_prop_active(prop_id, active, locked, auto_clear_ms, ports),
            EngineCommand::ClearProps { include_locked } => self.clear_props(include_locked),
            EngineCommand::StartAnnouncement { loop_id, slide_count, interval_ms, slide_durations_ms, shuffle, stop_on_cue, targets } => {
                self.start_announcement(loop_id, slide_count, interval_ms, slide_durations_ms, shuffle, stop_on_cue, targets, ports);
            }
            EngineCommand::AnnouncementAction { loop_id, action } => self.announcement_action(&loop_id, action, ports.now_ms),
            EngineCommand::Cue { item_id, .. } | EngineCommand::GoToItem { item_id } if self.audio_item(&item_id).is_some() => {
                self.play_music(MusicSource::Item { item_id }, ports, errors);
            }
            EngineCommand::RefreshService => {
                let Some(current) = self.state.service.as_ref().map(|s| s.service.clone()) else { return false };
                let resolved = ports.store.resolve_service(&current);
                return self.replace_service(resolved, &current.id, ports, errors);
            }

            nav @ (EngineCommand::Next
            | EngineCommand::Prev
            | EngineCommand::NextItem
            | EngineCommand::PrevItem
            | EngineCommand::Cue { .. }
            | EngineCommand::GoToItem { .. }
            | EngineCommand::NextStep
            | EngineCommand::PrevStep
            | EngineCommand::GoToStep { .. }) => {
                let Some(service) = &self.state.service else {
                    errors.push(error("navigation", "No service loaded; navigation has no effect."));
                    return false;
                };
                let (item, step) = navigation_target(service, &self.state.program_state, &nav);
                self.select(item, step, false, ports, errors);
            }
        }
        false
    }

    pub(super) fn replace_service(&mut self, resolved: anyhow::Result<LiveService>, id: &str, ports: &mut Ports, errors: &mut Vec<EngineEvent>) -> bool {
        let live = match resolved {
            Ok(live) => live,
            Err(e) => {
                errors.push(error("service", format!("Failed to save service {id}: {e:#}")));
                return false;
            }
        };
        if self.state.service.as_ref().map(|s| s.id()) != Some(id) {
            return false;
        }
        let active_id = self.state.program_state.active_item_id.clone();
        let find = |s: &LiveService| active_id.as_deref().and_then(|id| s.item(id)).cloned();
        let old_item = self.state.service.as_ref().and_then(find);
        let new_item = find(&live);
        let media_changed = old_item.as_ref().map(|i| (&i.background, &i.kind)) != new_item.as_ref().map(|i| (&i.background, &i.kind));
        self.state.service = Some(live);
        let program = &self.state.program_state;
        let (item, step) = (program.active_item_id.clone(), program.active_step_index);
        self.select(item, step, media_changed, ports, errors);
        true
    }

    pub(super) fn media(
        &mut self,
        session_id: Option<SessionId>,
        action: MediaAction,
        ports: &mut Ports,
        errors: &mut Vec<EngineEvent>,
    ) {
        let state = &mut self.state;
        let is_music = match session_id {
            Some(id) => state.music.as_ref().is_some_and(|m| m.session_id == id),
            None => state.playback.is_none(),
        };
        let target = if is_music { state.music.as_mut() } else { state.playback.as_mut() };
        let Some(playback) = target else {
            errors.push(error("media", "No media is cued."));
            return;
        };
        if let Some(id) = session_id.filter(|&id| id != playback.session_id) {
            errors.push(error("media", format!("Ignored a command for an earlier media session ({id}).")));
            return;
        }
        let session_id = playback.session_id;
        match action {
            MediaAction::Play if playback.paused => {
                if playback.phase == PlaybackPhase::Ended {
                    let start = playback.start_ms;
                    seek(playback, start, ports);
                }
                playback.paused = false;
                if playback.running() {
                    ports.media.send(MediaDirective::Play { session_id });
                }
            }
            MediaAction::Pause if !playback.paused => {
                let was_running = playback.running();
                playback.paused = true;
                if was_running {
                    ports.media.send(MediaDirective::Pause { session_id });
                }
            }
            MediaAction::Play | MediaAction::Pause => {}
            MediaAction::Stop => {
                if playback.running() {
                    ports.media.send(MediaDirective::Pause { session_id });
                }
                playback.paused = true;
                let start = playback.start_ms;
                seek(playback, start, ports);
            }
            MediaAction::Seek { position_ms } => {
                let end = match (playback.end_ms, playback.duration_ms) {
                    (Some(end), Some(duration)) => Some(end.min(duration)),
                    (end, duration) => end.or(duration),
                };
                let position = end
                    .map(|end| position_ms.min(end.saturating_sub(1)))
                    .unwrap_or(position_ms)
                    .max(playback.start_ms);
                seek(playback, position, ports);
            }
            MediaAction::SetMuted { muted } => {
                if playback.muted != muted {
                    playback.muted = muted;
                    ports.media.send(MediaDirective::Configure { playback: playback.clone() });
                }
            }
            MediaAction::SetVolume { volume } => {
                let volume = volume.min(100);
                if playback.volume != volume {
                    playback.volume = volume;
                    ports.media.send(MediaDirective::Configure { playback: playback.clone() });
                }
            }
        }
    }
}

fn stage_timer(timer: Option<StageTimer>, action: TimerAction, now_ms: i64) -> Option<StageTimer> {
    match action {
        TimerAction::Start { duration_ms } => Some(StageTimer { duration_ms, remaining_ms: duration_ms as i64, running_since_ms: Some(now_ms) }),
        TimerAction::Clear => None,
        TimerAction::Pause => timer.map(|t| StageTimer { remaining_ms: t.remaining_at(now_ms), running_since_ms: None, ..t }),
        TimerAction::Resume => timer.map(|t| StageTimer { running_since_ms: t.running_since_ms.or(Some(now_ms)), ..t }),
        TimerAction::Adjust { delta_ms } => timer.map(|t| StageTimer { remaining_ms: t.remaining_ms + delta_ms, duration_ms: (t.duration_ms as i64 + delta_ms).max(0) as u64, ..t }),
    }
}
