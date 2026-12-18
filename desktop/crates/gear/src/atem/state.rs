use serde::Serialize;

use crate::link::Health;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    pub id: u16,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct AtemStatus {
    pub health: Health,
    pub product: String,
    pub sources: Vec<Source>,
    pub program: Option<u16>,
    pub problem: Option<String>,
}

fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

fn shown(id: u16) -> bool {
    id <= 100 || matches!(id, 1000 | 3010 | 3020)
}

pub fn learn(status: &mut AtemStatus, name: &[u8; 4], data: &[u8]) -> bool {
    match name {
        b"_pin" => status.product = text(data),
        b"InPr" if data.len() >= 22 => {
            let id = u16::from_be_bytes([data[0], data[1]]);
            let label = text(&data[2..22]);
            if shown(id) && !label.is_empty() {
                match status.sources.iter_mut().find(|s| s.id == id) {
                    Some(known) => known.name = label,
                    None => status.sources.push(Source { id, name: label }),
                }
            }
        }
        b"PrgI" if data.len() >= 4 && data[0] == 0 => status.program = Some(u16::from_be_bytes([data[2], data[3]])),
        b"InCm" => return true,
        _ => {}
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(id: u16, name: &str) -> Vec<u8> {
        let mut data = id.to_be_bytes().to_vec();
        let mut long = name.as_bytes().to_vec();
        long.resize(20, 0);
        data.extend(long);
        data.extend_from_slice(b"CAM1");
        data
    }

    #[test]
    fn the_initial_dump_fills_the_status() {
        let mut status = AtemStatus::default();
        learn(&mut status, b"_pin", b"ATEM Mini\0\0\0\0");
        learn(&mut status, b"InPr", &input(1, "Front camera"));
        learn(&mut status, b"InPr", &input(1000, "Black"));
        learn(&mut status, b"InPr", &input(4000, "Internal"));
        learn(&mut status, b"PrgI", &[0, 0, 0, 1]);
        learn(&mut status, b"InPr", &input(1, "Camera 1"));
        assert_eq!(status.product, "ATEM Mini");
        assert_eq!(status.sources.iter().map(|s| (s.id, s.name.as_str())).collect::<Vec<_>>(), [(1, "Camera 1"), (1000, "Black")]);
        assert_eq!(status.program, Some(1));
        assert!(learn(&mut status, b"InCm", &[1, 0, 0, 0]));
    }
}
