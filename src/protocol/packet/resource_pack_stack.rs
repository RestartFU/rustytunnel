use crate::protocol::*;

pub mod constants {
    pub const EDITOR_PACK_TYPE_NONE: i32 = 0;
    pub const EDITOR_PACK_TYPE_CORE: i32 = 1;
    pub const EDITOR_PACK_TYPE_ANNOTATION: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackStack {
    pub texture_pack_required: bool,
    pub texture_packs: Vec<StackResourcePack>,
    pub base_game_version: String,
    pub experiments: Vec<ExperimentData>,
    pub experiments_previously_toggled: bool,
    pub editor_pack_types: u8,
}

impl Packet for ResourcePackStack {
    const ID: u32 = 7;
}

impl Wire for ResourcePackStack {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.texture_pack_required)?;
        io.slice(&mut self.texture_packs, Wire::marshal)?;
        io.string(&mut self.base_game_version)?;
        io.slice_u32(&mut self.experiments, Wire::marshal)?;
        io.bool(&mut self.experiments_previously_toggled)?;
        io.u8(&mut self.editor_pack_types)?;
        Ok(())
    }
}
