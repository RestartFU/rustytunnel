use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerAction {
    pub entity_runtime_id: u64,
    pub action_type: i32,
    pub block_position: BlockPos,
    pub result_position: BlockPos,
    pub block_face: i32,
}

impl Packet for PlayerAction {
    const ID: u32 = 36;
}

impl Wire for PlayerAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.var_i32(&mut self.action_type)?;
        io.block_pos(&mut self.block_position)?;
        io.block_pos(&mut self.result_position)?;
        io.var_i32(&mut self.block_face)?;
        Ok(())
    }
}
