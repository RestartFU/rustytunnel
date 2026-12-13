use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Login {
    pub client_protocol: i32,
    pub connection_request: Vec<u8>,
}

impl Packet for Login {
    const ID: u32 = 1;
}

impl Wire for Login {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.be_i32(&mut self.client_protocol)?;
        io.byte_slice(&mut self.connection_request)?;
        Ok(())
    }
}
