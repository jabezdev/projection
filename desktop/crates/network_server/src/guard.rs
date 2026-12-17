use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::throttle::Throttle;

const REQUESTS_PER_SECOND: f64 = 20.0;
const REQUEST_BURST: f64 = 40.0;
const MAX_FAILURES: usize = 5;
const FAILURE_WINDOW: Duration = Duration::from_secs(60);
const LOCKOUT: Duration = Duration::from_secs(15 * 60);
const MAX_ADDRESSES: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Slow,
    Locked,
}

struct Entry {
    throttle: Throttle,
    failures: VecDeque<Instant>,
    locked_until: Option<Instant>,
    seen: Instant,
}

#[derive(Default)]
pub(crate) struct Guard {
    entries: Mutex<HashMap<IpAddr, Entry>>,
}

impl Guard {
    pub(crate) fn admit(&self, ip: IpAddr, now: Instant) -> Result<(), Refusal> {
        if ip.is_loopback() {
            return Ok(());
        }
        let mut entries = self.entries.lock().expect("guard poisoned");
        let entry = Self::entry(&mut entries, ip, now);
        if entry.locked_until.is_some_and(|until| until > now) {
            return Err(Refusal::Locked);
        }
        if entry.throttle.allow(now) { Ok(()) } else { Err(Refusal::Slow) }
    }

    pub(crate) fn failed(&self, ip: IpAddr, now: Instant) {
        if ip.is_loopback() {
            return;
        }
        let mut entries = self.entries.lock().expect("guard poisoned");
        let entry = Self::entry(&mut entries, ip, now);
        while entry.failures.front().is_some_and(|at| now.duration_since(*at) > FAILURE_WINDOW) {
            entry.failures.pop_front();
        }
        entry.failures.push_back(now);
        if entry.failures.len() >= MAX_FAILURES {
            entry.failures.clear();
            entry.locked_until = Some(now + LOCKOUT);
            log::warn!("Locked {ip} out of the PALTO API for 15 minutes after {MAX_FAILURES} wrong tokens");
        }
    }

    fn entry(entries: &mut HashMap<IpAddr, Entry>, ip: IpAddr, now: Instant) -> &mut Entry {
        if !entries.contains_key(&ip) && entries.len() >= MAX_ADDRESSES {
            entries.retain(|_, entry| entry.locked_until.is_some_and(|until| until > now) || now.duration_since(entry.seen) < FAILURE_WINDOW);
            if entries.len() >= MAX_ADDRESSES {
                if let Some(oldest) = entries.iter().min_by_key(|(_, entry)| entry.seen).map(|(ip, _)| *ip) {
                    entries.remove(&oldest);
                }
            }
        }
        let entry = entries.entry(ip).or_insert_with(|| Entry { throttle: Throttle::new(REQUESTS_PER_SECOND, REQUEST_BURST, now), failures: VecDeque::new(), locked_until: None, seen: now });
        entry.seen = now;
        entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(last: u8) -> IpAddr {
        IpAddr::from([192, 168, 1, last])
    }

    #[test]
    fn five_wrong_tokens_lock_an_address_for_fifteen_minutes() {
        let guard = Guard::default();
        let now = Instant::now();
        for _ in 0..MAX_FAILURES {
            assert_eq!(guard.admit(ip(5), now), Ok(()));
            guard.failed(ip(5), now);
        }
        assert_eq!(guard.admit(ip(5), now), Err(Refusal::Locked));
        assert_eq!(guard.admit(ip(6), now), Ok(()), "other addresses are unaffected");
        assert_eq!(guard.admit(ip(5), now + LOCKOUT + Duration::from_secs(1)), Ok(()));
    }

    #[test]
    fn a_flood_is_slowed_but_this_computer_is_never_refused() {
        let guard = Guard::default();
        let now = Instant::now();
        let accepted = (0..100).filter(|_| guard.admit(ip(9), now).is_ok()).count();
        assert_eq!(accepted, REQUEST_BURST as usize);
        assert!((0..1000).all(|_| guard.admit(IpAddr::from([127, 0, 0, 1]), now).is_ok()));
    }

    #[test]
    fn the_table_of_addresses_stays_bounded() {
        let guard = Guard::default();
        let now = Instant::now();
        for a in 0..=255u8 {
            for b in 0..2u8 {
                guard.failed(IpAddr::from([10, 0, b, a]), now);
            }
        }
        assert!(guard.entries.lock().unwrap().len() <= MAX_ADDRESSES);
    }
}
