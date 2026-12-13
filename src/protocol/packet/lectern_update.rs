use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LecternUpdate {
    pub page: u8,
    pub page_count: u8,
    pub position: BlockPos,
}

impl Packet for LecternUpdate {
    const ID: u32 = 125;
}

impl Wire for LecternUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.page)?;
        io.u8(&mut self.page_count)?;
        io.block_pos(&mut self.position)?;
        Ok(())
    }
}
