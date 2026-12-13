use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkChunkPublisherUpdate {
    pub position: BlockPos,
    pub radius: u32,
    pub saved_chunks: Vec<ChunkPos>,
}

impl Packet for NetworkChunkPublisherUpdate {
    const ID: u32 = 121;
}

impl Wire for NetworkChunkPublisherUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_u32(&mut self.radius)?;
        let mut n = self.saved_chunks.len().try_into()?;
        io.u32(&mut n)?;
        ensure!(n <= 9216, "too many saved chunks");
        let limit = io.slice_limit;
        io.slice_limit = 9216;
        let result = io.elements(&mut self.saved_chunks, n as usize, |v, io| io.chunk_pos(v));
        io.slice_limit = limit;
        result?;
        Ok(())
    }
}
