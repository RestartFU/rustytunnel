use crate::protocol::*;

pub mod constants {
    pub const BLOCK_UPDATE_NEIGHBOURS: i32 = 1;
    pub const BLOCK_UPDATE_NETWORK: i32 = 2;
    pub const BLOCK_UPDATE_NO_GRAPHICS: i32 = 4;
    pub const BLOCK_UPDATE_PRIORITY: i32 = 8;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateBlock {
    pub position: BlockPos,
    pub new_block_runtime_id: u32,
    pub flags: u32,
    pub layer: u32,
}

impl Packet for UpdateBlock {
    const ID: u32 = 21;
}

impl Wire for UpdateBlock {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_u32(&mut self.new_block_runtime_id)?;
        io.var_u32(&mut self.flags)?;
        io.var_u32(&mut self.layer)?;
        Ok(())
    }
}
