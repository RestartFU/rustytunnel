use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockActorData {
    pub position: BlockPos,
    pub nbt_data: Compound,
}

impl Packet for BlockActorData {
    const ID: u32 = 56;
}

impl Wire for BlockActorData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.nbt(&mut self.nbt_data)?;
        Ok(())
    }
}
