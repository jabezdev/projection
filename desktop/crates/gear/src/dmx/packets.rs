use super::settings::CHANNELS;

pub const ARTNET_PORT: u16 = 6454;
pub const SACN_PORT: u16 = 5568;

pub fn artnet(universe: u16, sequence: u8, frame: &[u8; CHANNELS]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(18 + CHANNELS);
    packet.extend_from_slice(b"Art-Net\0");
    packet.extend_from_slice(&[0x00, 0x50, 0, 14, sequence, 0, universe as u8, ((universe >> 8) & 0x7f) as u8]);
    packet.extend_from_slice(&(CHANNELS as u16).to_be_bytes());
    packet.extend_from_slice(frame);
    packet
}

pub fn sacn(universe: u16, sequence: u8, cid: &[u8; 16], source: &str, frame: &[u8; CHANNELS]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(638);
    packet.extend_from_slice(&[0x00, 0x10, 0x00, 0x00]);
    packet.extend_from_slice(b"ASC-E1.17\0\0\0");
    packet.extend_from_slice(&(0x7000u16 | 622).to_be_bytes());
    packet.extend_from_slice(&4u32.to_be_bytes());
    packet.extend_from_slice(cid);
    packet.extend_from_slice(&(0x7000u16 | 600).to_be_bytes());
    packet.extend_from_slice(&2u32.to_be_bytes());
    let mut name = [0u8; 64];
    let bytes = source.as_bytes();
    name[..bytes.len().min(63)].copy_from_slice(&bytes[..bytes.len().min(63)]);
    packet.extend_from_slice(&name);
    packet.push(100);
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.push(sequence);
    packet.push(0);
    packet.extend_from_slice(&universe.to_be_bytes());
    packet.extend_from_slice(&(0x7000u16 | 523).to_be_bytes());
    packet.extend_from_slice(&[2, 0xa1, 0, 0, 0, 1]);
    packet.extend_from_slice(&(CHANNELS as u16 + 1).to_be_bytes());
    packet.push(0);
    packet.extend_from_slice(frame);
    packet
}

pub fn sacn_multicast(universe: u16) -> String {
    format!("239.255.{}.{}", universe >> 8, universe & 0xff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artnet_packets_follow_the_artdmx_layout() {
        let mut frame = [0u8; CHANNELS];
        frame[0] = 255;
        let packet = artnet(0x0102, 9, &frame);
        assert_eq!(&packet[..8], b"Art-Net\0");
        assert_eq!(packet[8..10], [0x00, 0x50]);
        assert_eq!(packet[12], 9);
        assert_eq!(packet[14..16], [0x02, 0x01]);
        assert_eq!(packet[16..18], [0x02, 0x00]);
        assert_eq!(packet[18], 255);
        assert_eq!(packet.len(), 18 + 512);
    }

    #[test]
    fn sacn_packets_are_the_standard_638_bytes() {
        let mut frame = [0u8; CHANNELS];
        frame[511] = 7;
        let packet = sacn(1, 3, &[1; 16], "PALTO", &frame);
        assert_eq!(packet.len(), 638);
        assert_eq!(&packet[4..16], b"ASC-E1.17\0\0\0");
        assert_eq!(packet[16..18], [0x72, 0x6e]);
        assert_eq!(packet[44..49], *b"PALTO");
        assert_eq!(packet[108], 100);
        assert_eq!(packet[111], 3);
        assert_eq!(packet[113..115], [0, 1]);
        assert_eq!(packet[117], 2);
        assert_eq!(packet[123..125], [0x02, 0x01]);
        assert_eq!(packet[125], 0);
        assert_eq!(packet[637], 7);
        assert_eq!(sacn_multicast(258), "239.255.1.2");
    }
}
