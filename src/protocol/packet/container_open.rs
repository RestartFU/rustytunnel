use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerOpen {
    pub window_id: u8,
    pub container_type: u8,
    pub container_position: BlockPos,
    pub container_entity_unique_id: i64,
}

impl Packet for ContainerOpen {
    const ID: u32 = 46;
}

impl Wire for ContainerOpen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.container_type)?;
        io.block_pos(&mut self.container_position)?;
        io.var_i64(&mut self.container_entity_unique_id)?;
        Ok(())
    }
}
