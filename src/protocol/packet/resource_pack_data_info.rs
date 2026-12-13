use crate::protocol::*;

pub mod constants {
    pub const RESOURCE_PACK_TYPE_ADDON: i32 = 1;
    pub const RESOURCE_PACK_TYPE_CACHED: i32 = 2;
    pub const RESOURCE_PACK_TYPE_COPY_PROTECTED: i32 = 3;
    pub const RESOURCE_PACK_TYPE_BEHAVIOUR: i32 = 4;
    pub const RESOURCE_PACK_TYPE_PERSONA_PIECE: i32 = 5;
    pub const RESOURCE_PACK_TYPE_RESOURCES: i32 = 6;
    pub const RESOURCE_PACK_TYPE_SKINS: i32 = 7;
    pub const RESOURCE_PACK_TYPE_WORLD_TEMPLATE: i32 = 8;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackDataInfo {
    pub uuid: String,
    pub data_chunk_size: u32,
    pub chunk_count: u32,
    pub size: u64,
    pub hash: Vec<u8>,
    pub premium: bool,
    pub pack_type: u8,
}

impl Packet for ResourcePackDataInfo {
    const ID: u32 = 82;
}

impl Wire for ResourcePackDataInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.u32(&mut self.data_chunk_size)?;
        io.u32(&mut self.chunk_count)?;
        io.u64(&mut self.size)?;
        io.byte_slice(&mut self.hash)?;
        io.bool(&mut self.premium)?;
        io.u8(&mut self.pack_type)?;
        Ok(())
    }
}
