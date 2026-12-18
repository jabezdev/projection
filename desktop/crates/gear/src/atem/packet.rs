pub const HEADER: usize = 12;
pub const PORT: u16 = 9910;

pub mod flag {
    pub const ACK_REQUEST: u8 = 0x01;
    pub const NEW_SESSION: u8 = 0x02;
    pub const RETRANSMIT: u8 = 0x04;
    pub const ACK_REPLY: u8 = 0x10;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub flags: u8,
    pub session: u16,
    pub ack: u16,
    pub id: u16,
}

pub fn parse(bytes: &[u8]) -> Option<(Header, &[u8])> {
    if bytes.len() < HEADER {
        return None;
    }
    let length = (usize::from(bytes[0] & 0x07) << 8) | usize::from(bytes[1]);
    if length < HEADER || length > bytes.len() {
        return None;
    }
    let word = |at: usize| u16::from_be_bytes([bytes[at], bytes[at + 1]]);
    let header = Header { flags: bytes[0] >> 3, session: word(2), ack: word(4), id: word(10) };
    Some((header, &bytes[HEADER..length]))
}

pub fn build(flags: u8, session: u16, ack: u16, id: u16, payload: &[u8]) -> Vec<u8> {
    let length = HEADER + payload.len();
    let mut packet = Vec::with_capacity(length);
    packet.push((flags << 3) | ((length >> 8) as u8 & 0x07));
    packet.push(length as u8);
    packet.extend_from_slice(&session.to_be_bytes());
    packet.extend_from_slice(&ack.to_be_bytes());
    packet.extend_from_slice(&[0; 4]);
    packet.extend_from_slice(&id.to_be_bytes());
    packet.extend_from_slice(payload);
    packet
}

pub fn hello() -> Vec<u8> {
    let mut packet = build(flag::NEW_SESSION, 0x53ab, 0, 0, &[1, 0, 0, 0, 0, 0, 0, 0]);
    packet[9] = 0x3a;
    packet
}

pub fn is_hello_reply(header: &Header, payload: &[u8]) -> bool {
    header.flags & flag::NEW_SESSION != 0 && payload.first() == Some(&2)
}

pub fn ack(session: u16, id: u16) -> Vec<u8> {
    build(flag::ACK_REPLY, session, id, 0, &[])
}

pub fn commands(payload: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    let mut rest = payload;
    std::iter::from_fn(move || {
        let length = usize::from(u16::from_be_bytes([*rest.first()?, *rest.get(1)?]));
        if length < 8 || length > rest.len() {
            return None;
        }
        let name = [rest[4], rest[5], rest[6], rest[7]];
        let data = &rest[8..length];
        rest = &rest[length..];
        Some((name, data))
    })
}

pub fn command(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + data.len());
    bytes.extend_from_slice(&((8 + data.len()) as u16).to_be_bytes());
    bytes.extend_from_slice(&[0, 0]);
    bytes.extend_from_slice(name);
    bytes.extend_from_slice(data);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hello_matches_the_documented_bytes() {
        assert_eq!(hello(), [0x10, 0x14, 0x53, 0xab, 0, 0, 0, 0, 0, 0x3a, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn packets_round_trip_with_commands() {
        let payload = [command(b"PrgI", &[0, 0, 0, 3]), command(b"InCm", &[1, 0, 0, 0])].concat();
        let bytes = build(flag::ACK_REQUEST, 0x8001, 0, 7, &payload);
        let (header, body) = parse(&bytes).unwrap();
        assert_eq!(header, Header { flags: flag::ACK_REQUEST, session: 0x8001, ack: 0, id: 7 });
        let names: Vec<_> = commands(body).map(|(name, data)| (name, data.to_vec())).collect();
        assert_eq!(names, [(*b"PrgI", vec![0, 0, 0, 3]), (*b"InCm", vec![1, 0, 0, 0])]);
    }

    #[test]
    fn short_or_lying_packets_are_ignored() {
        assert!(parse(&[0x10, 0x14, 0, 0]).is_none());
        let mut bytes = build(0, 1, 0, 0, &[]);
        bytes[1] = 200;
        assert!(parse(&bytes).is_none());
        assert_eq!(commands(&[0, 40, 0, 0, b'A', b'B', b'C', b'D']).count(), 0);
    }
}
