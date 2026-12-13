use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientToServerHandshake {}

impl Packet for ClientToServerHandshake {
    const ID: u32 = 4;
}

impl Wire for ClientToServerHandshake {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
