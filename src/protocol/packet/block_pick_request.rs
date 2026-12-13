use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockPickRequest {
    pub position: BlockPos,
    pub add_block_nbt: bool,
    pub hot_bar_slot: u8,
}

impl Packet for BlockPickRequest {
    const ID: u32 = 34;
}

impl Wire for BlockPickRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.bool(&mut self.add_block_nbt)?;
        io.u8(&mut self.hot_bar_slot)?;
        Ok(())
    }
}
