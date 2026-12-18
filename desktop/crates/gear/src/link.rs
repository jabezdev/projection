use std::time::Duration;

use serde::Serialize;

pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(3);
pub const RETRY_MIN: Duration = Duration::from_secs(2);
pub const RETRY_MAX: Duration = Duration::from_secs(20);
pub const QUEUE: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkState {
    #[default]
    Off,
    Connecting,
    Connected,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Health {
    pub state: LinkState,
    pub message: String,
}

impl Health {
    pub fn off() -> Self {
        Self::default()
    }

    pub fn connecting(message: impl Into<String>) -> Self {
        Self { state: LinkState::Connecting, message: message.into() }
    }

    pub fn connected(message: impl Into<String>) -> Self {
        Self { state: LinkState::Connected, message: message.into() }
    }

    pub fn failed(message: impl Into<String>) -> Self {
        Self { state: LinkState::Failed, message: message.into() }
    }
}

pub fn backoff(attempt: u32) -> Duration {
    RETRY_MIN.saturating_mul(1 << attempt.min(4)).min(RETRY_MAX)
}

#[derive(Debug, Default)]
pub struct Retries {
    failures: u32,
}

impl Retries {
    pub fn succeeded(&mut self) {
        self.failures = 0;
    }

    pub fn failed(&mut self, reached: bool) -> (Duration, bool) {
        self.failures = if reached { 1 } else { self.failures + 1 };
        (backoff(self.failures - 1), self.failures == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_slow_down_to_a_ceiling() {
        assert_eq!(backoff(0), Duration::from_secs(2));
        assert_eq!(backoff(1), Duration::from_secs(4));
        assert_eq!(backoff(9), RETRY_MAX);
    }

    #[test]
    fn only_the_first_failure_in_a_row_is_news() {
        let mut retries = Retries::default();
        assert_eq!(retries.failed(false), (Duration::from_secs(2), true));
        assert_eq!(retries.failed(false), (Duration::from_secs(4), false));
        assert_eq!(retries.failed(true), (Duration::from_secs(2), true));
    }
}
