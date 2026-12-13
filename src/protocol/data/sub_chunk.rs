use crate::protocol::*;

pub mod constants {
    pub const HEIGHT_MAP_DATA_NONE: i32 = 0;
    pub const HEIGHT_MAP_DATA_HAS_DATA: i32 = 1;
    pub const HEIGHT_MAP_DATA_TOO_HIGH: i32 = 2;
    pub const HEIGHT_MAP_DATA_TOO_LOW: i32 = 3;
    pub const HEIGHT_MAP_DATA_ALL_COPIED: i32 = 4;
    pub const SUB_CHUNK_RESULT_UNDEFINED: i32 = 0;
    pub const SUB_CHUNK_RESULT_SUCCESS: i32 = 1;
    pub const SUB_CHUNK_RESULT_CHUNK_NOT_FOUND: i32 = 2;
    pub const SUB_CHUNK_RESULT_INVALID_DIMENSION: i32 = 3;
    pub const SUB_CHUNK_RESULT_PLAYER_NOT_FOUND: i32 = 4;
    pub const SUB_CHUNK_RESULT_INDEX_OUT_OF_BOUNDS: i32 = 5;
    pub const SUB_CHUNK_RESULT_SUCCESS_ALL_AIR: i32 = 6;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubChunkEntry {
    pub offset: SubChunkOffset,
    pub result: u8,
    pub raw_payload: Option<Vec<u8>>,
    pub height_map_type: u8,
    pub height_map_data: Option<HeightMap>,
    pub render_height_map_type: u8,
    pub render_height_map_data: Option<HeightMap>,
    pub blob_hash: Option<u64>,
}

impl Wire for SubChunkEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.offset.marshal(io)?;
        io.u8(&mut self.result)?;
        io.optional(&mut self.raw_payload, |v, io| io.byte_slice(v))?;
        io.u8(&mut self.height_map_type)?;
        io.optional(&mut self.height_map_data, Wire::marshal)?;
        io.u8(&mut self.render_height_map_type)?;
        io.optional(&mut self.render_height_map_data, Wire::marshal)?;
        io.optional(&mut self.blob_hash, |v, io| io.u64(v))?;
        Ok(())
    }
}

impl Wire for SubChunkOffset {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.iter_mut().try_for_each(|b| io.i8(b))
    }
}

impl Wire for HeightMap {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        for row in self {
            let mut n = 16;
            io.var_u32(&mut n)?;
            ensure!(n == 16, "invalid height map");
            for x in row {
                io.i8(x)?;
            }
        }
        Ok(())
    }
}
