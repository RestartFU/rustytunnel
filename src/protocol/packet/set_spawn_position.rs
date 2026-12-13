use crate::protocol::*;

pub mod constants {
    pub const SPAWN_TYPE_PLAYER: i32 = 0;
    pub const SPAWN_TYPE_WORLD: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetSpawnPosition {
    pub spawn_type: i32,
    pub position: BlockPos,
    pub dimension: i32,
    pub spawn_position: BlockPos,
}

impl Packet for SetSpawnPosition {
    const ID: u32 = 43;
}

impl Wire for SetSpawnPosition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.spawn_type)?;
        io.block_pos(&mut self.position)?;
        io.var_i32(&mut self.dimension)?;
        io.block_pos(&mut self.spawn_position)?;
        Ok(())
    }
}
