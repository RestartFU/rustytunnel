use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerStats {
    pub server_time: f32,
    pub network_time: f32,
}

impl Packet for ServerStats {
    const ID: u32 = 192;
}

impl Wire for ServerStats {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.server_time)?;
        io.f32(&mut self.network_time)?;
        Ok(())
    }
}
