use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordStarted {
    pub position: BlockPos,
    pub handle: u64,
}

impl Packet for RecordStarted {
    const ID: u32 = 352;
}

impl Wire for RecordStarted {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.u64(&mut self.handle)?;
        Ok(())
    }
}
