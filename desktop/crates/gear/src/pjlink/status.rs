use serde::Serialize;

use super::protocol::Reply;
use crate::link::Health;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Power {
    #[default]
    Unknown,
    Standby,
    On,
    Cooling,
    Warming,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ProjectorStatus {
    pub health: Health,
    pub name: String,
    pub power: Power,
    pub blanked: Option<bool>,
    pub lamp_hours: Option<u32>,
    pub fault: Option<String>,
    pub problem: Option<String>,
}

pub const QUERIES: [(&str, &str); 5] = [("POWR", "?"), ("AVMT", "?"), ("LAMP", "?"), ("ERST", "?"), ("NAME", "?")];

pub fn read(status: &mut ProjectorStatus, replies: &[Reply]) {
    for reply in replies {
        let Ok(value) = &reply.value else { continue };
        match reply.name.as_str() {
            "POWR" => {
                status.power = match value.as_str() {
                    "0" => Power::Standby,
                    "1" => Power::On,
                    "2" => Power::Cooling,
                    "3" => Power::Warming,
                    _ => Power::Unknown,
                }
            }
            "AVMT" => status.blanked = Some(matches!(value.as_str(), "11" | "21" | "31")),
            "LAMP" => status.lamp_hours = value.split(' ').next().and_then(|hours| hours.parse().ok()),
            "ERST" => status.fault = faults(value),
            "NAME" => status.name = value.clone(),
            _ => {}
        }
    }
}

fn faults(value: &str) -> Option<String> {
    const PARTS: [&str; 6] = ["fan", "lamp", "temperature", "cover", "filter", "other"];
    let found: Vec<String> = value
        .chars()
        .zip(PARTS)
        .filter_map(|(level, part)| match level {
            '1' => Some(format!("{part} warning")),
            '2' => Some(format!("{part} error")),
            _ => None,
        })
        .collect();
    (!found.is_empty()).then(|| found.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pjlink::protocol::reply;

    #[test]
    fn replies_fill_the_status() {
        let replies: Vec<Reply> = ["%1POWR=1", "%1AVMT=31", "%1LAMP=2012 1", "%1ERST=000200", "%1NAME=Hall left"].iter().filter_map(|l| reply(l)).collect();
        let mut status = ProjectorStatus::default();
        read(&mut status, &replies);
        assert_eq!((status.power, status.blanked, status.lamp_hours), (Power::On, Some(true), Some(2012)));
        assert_eq!(status.fault.as_deref(), Some("cover error"));
        assert_eq!(status.name, "Hall left");
        read(&mut status, &[reply("%1ERST=000000").unwrap(), reply("%1AVMT=30").unwrap()]);
        assert_eq!((status.fault, status.blanked), (None, Some(false)));
    }
}
