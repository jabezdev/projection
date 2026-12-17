use super::{Vars, vars_put};
use crate::{StageTimer, TimerKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerTone {
    Calm,
    Warn,
    Over,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerView {
    pub text: String,
    pub label: &'static str,
    pub tone: TimerTone,
}

pub fn format_clock(ms: i64) -> String {
    let over = ms < 0;
    let seconds = if over { (-ms + 999) / 1000 } else { (ms + 999) / 1000 };
    let (h, m, s) = (seconds / 3600, (seconds / 60) % 60, seconds % 60);
    let sign = if over { "+" } else { "" };
    if h > 0 { format!("{sign}{h}:{m:02}:{s:02}") } else { format!("{sign}{m}:{s:02}") }
}

pub fn timer_view(timer: &StageTimer, now_ms: i64, warn_ms: i64) -> TimerView {
    let value = timer.remaining_at(now_ms);
    let text = format_clock(value);
    let paused = timer.running_since_ms.is_none();
    if timer.kind == TimerKind::Up {
        return TimerView { text, label: if paused { "Paused" } else { "Elapsed" }, tone: TimerTone::Calm };
    }
    let (calm, warn, over) = match timer.kind {
        TimerKind::ToTime => ("Starts in", "Starting soon", "Past the time"),
        _ => ("Time left", "Wrap up", "Over time"),
    };
    if value <= 0 {
        TimerView { text, label: over, tone: TimerTone::Over }
    } else if value <= warn_ms {
        TimerView { text, label: warn, tone: TimerTone::Warn }
    } else {
        TimerView { text, label: if paused { "Paused" } else { calm }, tone: TimerTone::Calm }
    }
}

pub fn timer_vars(vars: &mut Vars, timer: Option<&StageTimer>, now_ms: i64, warn_ms: i64) -> Option<TimerTone> {
    let view = timer.map(|t| timer_view(t, now_ms, warn_ms));
    vars_put(vars, "timer", view.as_ref().map_or("", |v| v.text.as_str()));
    vars_put(vars, "timer.label", view.as_ref().map_or("", |v| v.label));
    view.map(|v| v.tone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timer(kind: TimerKind, remaining_ms: i64, running: bool) -> StageTimer {
        StageTimer { duration_ms: 0, remaining_ms, running_since_ms: running.then_some(0), kind }
    }

    #[test]
    fn clocks_format_minutes_hours_and_overtime() {
        assert_eq!(format_clock(61_500), "1:02");
        assert_eq!(format_clock(3_605_000), "1:00:05");
        assert_eq!(format_clock(-65_000), "+1:05");
    }

    #[test]
    fn a_countdown_turns_amber_then_red() {
        let t = timer(TimerKind::Down, 300_000, true);
        assert_eq!(timer_view(&t, 0, 120_000), TimerView { text: "5:00".into(), label: "Time left", tone: TimerTone::Calm });
        assert_eq!(timer_view(&t, 200_000, 120_000), TimerView { text: "1:40".into(), label: "Wrap up", tone: TimerTone::Warn });
        assert_eq!(timer_view(&t, 310_000, 120_000), TimerView { text: "+0:10".into(), label: "Over time", tone: TimerTone::Over });
    }

    #[test]
    fn a_count_up_never_warns_and_a_paused_timer_says_so() {
        let up = timer(TimerKind::Up, 0, true);
        assert_eq!(timer_view(&up, 4_000_000, 120_000), TimerView { text: "1:06:40".into(), label: "Elapsed", tone: TimerTone::Calm });
        assert_eq!(timer_view(&timer(TimerKind::Down, 300_000, false), 0, 120_000).label, "Paused");
        assert_eq!(timer_view(&timer(TimerKind::ToTime, 600_000, true), 0, 120_000).label, "Starts in");
    }

    #[test]
    fn timer_tokens_are_empty_without_a_timer() {
        let mut vars = Vars::new();
        assert_eq!(timer_vars(&mut vars, None, 0, 0), None);
        assert_eq!(vars.get("timer").map(String::as_str), Some(""));
        assert_eq!(timer_vars(&mut vars, Some(&timer(TimerKind::Down, 90_000, true)), 0, 60_000), Some(TimerTone::Calm));
        assert_eq!(vars.get("timer").map(String::as_str), Some("1:30"));
    }
}
