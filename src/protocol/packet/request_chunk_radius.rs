use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestChunkRadius {
    pub chunk_radius: i32,
    pub max_chunk_radius: u8,
}

impl Packet for RequestChunkRadius {
    const ID: u32 = 69;
}

impl Wire for RequestChunkRadius {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.chunk_radius)?;
        io.u8(&mut self.max_chunk_radius)?;
        Ok(())
    }
}
