use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubChunkRequest {
    pub dimension: i32,
    pub offsets: Vec<SubChunkOffset>,
    pub position: SubChunkPos,
}

impl Packet for SubChunkRequest {
    const ID: u32 = 175;
}

impl Wire for SubChunkRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.dimension)?;
        io.slice(&mut self.offsets, Wire::marshal)?;
        io.sub_chunk_pos(&mut self.position)?;
        Ok(())
    }
}
