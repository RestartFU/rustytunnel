use crate::protocol::*;

pub mod constants {
    pub const STRUCTURE_MIRROR_NONE: i32 = 0;
    pub const STRUCTURE_MIRROR_X_AXIS: i32 = 1;
    pub const STRUCTURE_MIRROR_Z_AXIS: i32 = 2;
    pub const STRUCTURE_MIRROR_BOTH_AXES: i32 = 3;
    pub const STRUCTURE_ROTATION_NONE: i32 = 0;
    pub const STRUCTURE_ROTATION_ROTATE90: i32 = 1;
    pub const STRUCTURE_ROTATION_ROTATE180: i32 = 2;
    pub const STRUCTURE_ROTATION_ROTATE270: i32 = 3;
    pub const ANIMATION_MODE_NONE: i32 = 0;
    pub const ANIMATION_MODE_LAYERS: i32 = 1;
    pub const ANIMATION_MODE_BLOCKS: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureSettings {
    pub palette_name: String,
    pub ignore_entities: bool,
    pub ignore_blocks: bool,
    pub allow_non_ticking_chunks: bool,
    pub size: BlockPos,
    pub offset: BlockPos,
    pub last_editing_player_unique_id: i64,
    pub rotation: u8,
    pub mirror: u8,
    pub animation_mode: u8,
    pub animation_duration: f32,
    pub integrity: f32,
    pub seed: u32,
    pub pivot: Vec3,
}

impl Wire for StructureSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.palette_name)?;
        io.bool(&mut self.ignore_entities)?;
        io.bool(&mut self.ignore_blocks)?;
        io.bool(&mut self.allow_non_ticking_chunks)?;
        io.block_pos(&mut self.size)?;
        io.block_pos(&mut self.offset)?;
        io.var_i64(&mut self.last_editing_player_unique_id)?;
        io.u8(&mut self.rotation)?;
        io.u8(&mut self.mirror)?;
        io.u8(&mut self.animation_mode)?;
        io.f32(&mut self.animation_duration)?;
        io.f32(&mut self.integrity)?;
        io.u32(&mut self.seed)?;
        io.vec3(&mut self.pivot)?;
        Ok(())
    }
}
