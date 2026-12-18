use super::packet::command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtemCommand {
    Program(u16),
    Preview(u16),
    Cut,
    Auto,
    Key { keyer: u8, on: bool },
    Macro(u16),
}

impl AtemCommand {
    pub fn bytes(self) -> Vec<u8> {
        match self {
            AtemCommand::Program(source) => source_command(b"CPgI", source),
            AtemCommand::Preview(source) => source_command(b"CPvI", source),
            AtemCommand::Cut => command(b"DCut", &[0, 0, 0, 0]),
            AtemCommand::Auto => command(b"DAut", &[0, 0, 0, 0]),
            AtemCommand::Key { keyer, on } => command(b"CKOn", &[0, keyer.saturating_sub(1), u8::from(on), 0]),
            AtemCommand::Macro(index) => command(b"MAct", &[(index >> 8) as u8, index as u8, 0, 0]),
        }
    }
}

fn source_command(name: &[u8; 4], source: u16) -> Vec<u8> {
    command(name, &[0, 0, (source >> 8) as u8, source as u8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_have_the_wire_layout() {
        assert_eq!(AtemCommand::Program(0x0102).bytes(), [0, 12, 0, 0, b'C', b'P', b'g', b'I', 0, 0, 1, 2]);
        assert_eq!(AtemCommand::Key { keyer: 1, on: true }.bytes()[8..], [0, 0, 1, 0]);
        assert_eq!(AtemCommand::Macro(5).bytes()[4..8], *b"MAct");
        assert_eq!(AtemCommand::Cut.bytes()[4..8], *b"DCut");
    }
}
