use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSubChunkBlocks {
    pub position: BlockPos,
    pub blocks: Vec<BlockChangeEntry>,
    pub extra: Vec<BlockChangeEntry>,
}

impl Packet for UpdateSubChunkBlocks {
    const ID: u32 = 172;
}

impl Wire for UpdateSubChunkBlocks {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.slice(&mut self.blocks, Wire::marshal)?;
        io.slice(&mut self.extra, Wire::marshal)?;
        Ok(())
    }
}
