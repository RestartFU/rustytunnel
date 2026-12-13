use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerClose {
    pub window_id: u8,
    pub container_type: u8,
    pub server_side: bool,
}

impl Packet for ContainerClose {
    const ID: u32 = 47;
}

impl Wire for ContainerClose {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.container_type)?;
        io.bool(&mut self.server_side)?;
        Ok(())
    }
}
