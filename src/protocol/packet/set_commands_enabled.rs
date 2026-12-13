use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetCommandsEnabled {
    pub enabled: bool,
}

impl Packet for SetCommandsEnabled {
    const ID: u32 = 59;
}

impl Wire for SetCommandsEnabled {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
