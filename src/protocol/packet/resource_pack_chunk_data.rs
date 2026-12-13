use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackChunkData {
    pub uuid: String,
    pub chunk_index: u32,
    pub data_offset: u64,
    pub data: Vec<u8>,
}

impl Packet for ResourcePackChunkData {
    const ID: u32 = 83;
}

impl Wire for ResourcePackChunkData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.u32(&mut self.chunk_index)?;
        io.u64(&mut self.data_offset)?;
        io.byte_slice(&mut self.data)?;
        Ok(())
    }
}
