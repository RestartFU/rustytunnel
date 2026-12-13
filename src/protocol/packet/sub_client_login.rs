use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubClientLogin {
    pub connection_request: Vec<u8>,
}

impl Packet for SubClientLogin {
    const ID: u32 = 94;
}

impl Wire for SubClientLogin {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.byte_slice(&mut self.connection_request)?;
        Ok(())
    }
}
