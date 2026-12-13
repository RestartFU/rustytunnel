use crate::protocol::*;

pub mod constants {
    pub const BLOCK_EVENT_CHANGE_CHEST_STATE: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockEvent {
    pub position: BlockPos,
    pub event_type: i32,
    pub event_data: i32,
}

impl Packet for BlockEvent {
    const ID: u32 = 26;
}

impl Wire for BlockEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_i32(&mut self.event_type)?;
        io.var_i32(&mut self.event_data)?;
        Ok(())
    }
}
