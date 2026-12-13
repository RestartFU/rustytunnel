use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestNetworkSettings {
    pub client_protocol: i32,
}

impl Packet for RequestNetworkSettings {
    const ID: u32 = 193;
}

impl Wire for RequestNetworkSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.be_i32(&mut self.client_protocol)?;
        Ok(())
    }
}
