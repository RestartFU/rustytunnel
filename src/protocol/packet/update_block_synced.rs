use crate::protocol::*;

pub mod constants {
    pub const BLOCK_TO_ENTITY_TRANSITION: i32 = 1;
    pub const ENTITY_TO_BLOCK_TRANSITION: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateBlockSynced {
    pub position: BlockPos,
    pub new_block_runtime_id: u32,
    pub flags: u32,
    pub layer: u32,
    pub entity_unique_id: u64,
    pub transition_type: u64,
}

impl Packet for UpdateBlockSynced {
    const ID: u32 = 110;
}

impl Wire for UpdateBlockSynced {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_u32(&mut self.new_block_runtime_id)?;
        io.var_u32(&mut self.flags)?;
        io.var_u32(&mut self.layer)?;
        io.var_u64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.transition_type)?;
        Ok(())
    }
}
