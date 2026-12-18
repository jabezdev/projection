use protocol::{Cleared, DisplayMode, Layer, MediaDirective, PlaybackKind};

use super::*;

type Visual = (bool, bool, bool, bool, bool);
const SHOWN: Visual = (false, false, false, false, false);
pub(super) const BLACK: Visual = (true, true, true, true, true);
pub(super) const CLEAR: Visual = (false, true, true, true, true);

fn visual(cleared: Cleared) -> Visual {
    (cleared.background, cleared.slide, cleared.graphics, cleared.lower_third, cleared.overlays)
}

fn with_visual(cleared: Cleared, (background, slide, graphics, lower_third, overlays): Visual) -> Cleared {
    Cleared { background, slide, graphics, lower_third, overlays, ..cleared }
}

fn is_preset(cleared: Cleared) -> bool {
    matches!(visual(cleared), BLACK | CLEAR)
}

impl Engine {
    pub(super) fn clear_layer(&mut self, layer: Layer, ports: &mut Ports) {
        let old = self.state.program_state.cleared;
        let mut cleared = old;
        cleared.set(layer, !cleared.get(layer));
        if !is_preset(cleared) {
            self.preset_from = None;
        } else if !is_preset(old) {
            self.preset_from = Some(old);
        }
        self.change_clears(cleared, ports);
    }

    pub(super) fn toggle_preset(&mut self, preset: Visual, ports: &mut Ports) {
        let now = self.state.program_state.cleared;
        let target = if visual(now) == preset {
            self.preset_from.take().filter(|from| !is_preset(*from)).map_or(SHOWN, visual)
        } else {
            if !is_preset(now) {
                self.preset_from = Some(now);
            }
            preset
        };
        self.change_clears(with_visual(now, target), ports);
    }

    pub(super) fn toggle_black(&mut self, ports: &mut Ports) {
        if self.state.program_state.display == DisplayMode::Black {
            self.state.program_state.display = DisplayMode::Live;
            self.resuspend(ports);
            return;
        }
        self.toggle_preset(BLACK, ports);
    }

    pub(super) fn show_black(&mut self, ports: &mut Ports) {
        if visual(self.state.program_state.cleared) != BLACK {
            self.toggle_preset(BLACK, ports);
        }
    }

    pub(super) fn restore_clears(&mut self, ports: &mut Ports) {
        if let Some(previous) = self.restore.take() {
            self.apply_clears(previous, ports);
        }
    }

    pub(super) fn unclear_for_navigation(&mut self, item_changed: bool, step_changed: bool, ports: &mut Ports) {
        let old = self.state.program_state.cleared;
        if visual(old) == BLACK {
            return;
        }
        let mut cleared = old;
        if item_changed || step_changed {
            cleared.slide = false;
            cleared.lower_third = false;
        }
        if item_changed {
            cleared.background = false;
            if cleared.audio {
                self.close_music(ports);
            }
            cleared.audio = false;
        }
        if cleared != old {
            self.restore = None;
            if !is_preset(cleared) {
                self.preset_from = None;
            }
            self.apply_clears(cleared, ports);
        }
    }

    pub(super) fn unclear_audio(&mut self, ports: &mut Ports) {
        let mut cleared = self.state.program_state.cleared;
        if cleared.audio {
            cleared.audio = false;
            self.restore = None;
            self.apply_clears(cleared, ports);
        }
    }

    pub(super) fn unclear_graphics(&mut self, ports: &mut Ports) {
        let mut cleared = self.state.program_state.cleared;
        if cleared.graphics {
            cleared.graphics = false;
            self.restore = None;
            if !is_preset(cleared) {
                self.preset_from = None;
            }
            self.apply_clears(cleared, ports);
        }
    }

    pub(super) fn unclear_messages(&mut self, ports: &mut Ports) {
        let mut cleared = self.state.program_state.cleared;
        if cleared.messages {
            cleared.messages = false;
            self.restore = None;
            self.apply_clears(cleared, ports);
        }
    }

    pub(super) fn unclear_overlays(&mut self, ports: &mut Ports) {
        let old = self.state.program_state.cleared;
        if visual(old) == BLACK || !old.overlays {
            return;
        }
        let mut cleared = old;
        cleared.overlays = false;
        self.restore = None;
        if !is_preset(cleared) {
            self.preset_from = None;
        }
        self.apply_clears(cleared, ports);
    }

    pub(super) fn set_frozen(&mut self, frozen: bool, ports: &mut Ports) {
        if self.state.program_state.frozen == frozen {
            return;
        }
        self.state.program_state.frozen = frozen;
        self.held_session = self.state.playback.as_ref().filter(|_| frozen).map(|p| p.session_id);
        self.resuspend(ports);
    }

    pub(super) fn resuspend(&mut self, ports: &mut Ports) {
        let program = &self.state.program_state;
        let logo = program.display == DisplayMode::Logo;
        let frozen = program.frozen;
        let held = self.held_session;
        let Some(playback) = self.state.playback.as_mut() else { return };
        let suspended = (playback.kind == PlaybackKind::Video && logo) || (frozen && held != Some(playback.session_id));
        if playback.suspended != suspended {
            let was_running = playback.running();
            playback.suspended = suspended;
            if was_running != playback.running() {
                ports.media.send(transport_directive(playback));
            }
        }
    }

    fn change_clears(&mut self, cleared: Cleared, ports: &mut Ports) {
        let old = self.state.program_state.cleared;
        if cleared == old {
            return;
        }
        self.restore = cleared.any().then_some(old);
        self.apply_clears(cleared, ports);
    }

    fn apply_clears(&mut self, cleared: Cleared, ports: &mut Ports) {
        self.state.program_state.cleared = cleared;
        self.state.program_state.can_restore = self.restore.is_some();
        for playback in [self.state.playback.as_mut(), self.state.music.as_mut()].into_iter().flatten().filter(|p| p.silenced != cleared.audio) {
            playback.silenced = cleared.audio;
            ports.media.send(MediaDirective::Configure { playback: playback.clone() });
        }
    }
}
