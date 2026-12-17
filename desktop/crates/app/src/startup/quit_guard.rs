use std::sync::Mutex;
use std::time::{Duration, Instant};

const SECOND_TRY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct QuitGuard {
    allowed: Mutex<bool>,
    asked: Mutex<Option<Instant>>,
}

impl QuitGuard {
    pub fn allow(&self) {
        if let Ok(mut allowed) = self.allowed.lock() {
            *allowed = true;
        }
    }

    pub fn should_ask(&self, on_air: bool) -> bool {
        if !on_air || self.allowed.lock().map_or(true, |allowed| *allowed) {
            return false;
        }
        let Ok(mut asked) = self.asked.lock() else { return false };
        let again = asked.is_some_and(|at| at.elapsed() < SECOND_TRY);
        *asked = Some(Instant::now());
        !again
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_asked_when_the_screens_are_hidden() {
        assert!(!QuitGuard::default().should_ask(false));
    }

    #[test]
    fn the_first_close_while_on_air_asks_and_a_quick_second_one_goes_through() {
        let guard = QuitGuard::default();
        assert!(guard.should_ask(true));
        assert!(!guard.should_ask(true));
    }

    #[test]
    fn a_confirmed_quit_is_never_asked_again() {
        let guard = QuitGuard::default();
        guard.allow();
        assert!(!guard.should_ask(true));
    }
}
