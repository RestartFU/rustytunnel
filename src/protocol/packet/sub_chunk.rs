use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubChunk {
    pub cache_enabled: bool,
    pub dimension: i32,
    pub position: SubChunkPos,
    pub sub_chunk_entries: Vec<SubChunkEntry>,
}

impl Packet for SubChunk {
    const ID: u32 = 174;
}

impl Wire for SubChunk {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.cache_enabled)?;
        io.var_i32(&mut self.dimension)?;
        io.sub_chunk_pos(&mut self.position)?;
        io.slice(&mut self.sub_chunk_entries, Wire::marshal)?;
        Ok(())
    }
}
