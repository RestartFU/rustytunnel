use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelChunk {
    pub position: ChunkPos,
    pub dimension: i32,
    pub sub_chunk_count: u32,
    pub sub_chunk_limit: Option<i32>,
    pub cache_enabled: bool,
    pub blob_hashes: Vec<u64>,
    pub raw_payload: Vec<u8>,
    pub client_biome_update: bool,
}

impl Packet for LevelChunk {
    const ID: u32 = 58;
}

impl Wire for LevelChunk {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.chunk_pos(&mut self.position)?;
        io.var_i32(&mut self.dimension)?;
        io.var_u32(&mut self.sub_chunk_count)?;
        ensure!(self.sub_chunk_count <= 64, "invalid LevelChunk");
        io.optional(&mut self.sub_chunk_limit, |v, io| io.var_i32(v))?;
        io.bool(&mut self.cache_enabled)?;
        io.slice(&mut self.blob_hashes, |v, io| io.u64(v))?;
        io.byte_slice(&mut self.raw_payload)?;
        io.bool(&mut self.client_biome_update)?;
        Ok(())
    }
}
