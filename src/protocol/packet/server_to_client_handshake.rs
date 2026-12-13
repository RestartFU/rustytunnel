use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerToClientHandshake {
    pub jwt: Vec<u8>,
}

impl Packet for ServerToClientHandshake {
    const ID: u32 = 3;
}

impl Wire for ServerToClientHandshake {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.byte_slice(&mut self.jwt)?;
        Ok(())
    }
}
