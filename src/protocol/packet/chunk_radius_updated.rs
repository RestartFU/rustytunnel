use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkRadiusUpdated {
    pub chunk_radius: i32,
}

impl Packet for ChunkRadiusUpdated {
    const ID: u32 = 70;
}

impl Wire for ChunkRadiusUpdated {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.chunk_radius)?;
        Ok(())
    }
}
