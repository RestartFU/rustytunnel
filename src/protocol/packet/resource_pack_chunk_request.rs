use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackChunkRequest {
    pub uuid: String,
    pub chunk_index: i32,
}

impl Packet for ResourcePackChunkRequest {
    const ID: u32 = 84;
}

impl Wire for ResourcePackChunkRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.i32(&mut self.chunk_index)?;
        Ok(())
    }
}
