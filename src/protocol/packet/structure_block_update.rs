use crate::protocol::*;

pub mod constants {
    pub const STRUCTURE_BLOCK_DATA: i32 = 0;
    pub const STRUCTURE_BLOCK_SAVE: i32 = 1;
    pub const STRUCTURE_BLOCK_LOAD: i32 = 2;
    pub const STRUCTURE_BLOCK_CORNER: i32 = 3;
    pub const STRUCTURE_BLOCK_INVALID: i32 = 4;
    pub const STRUCTURE_BLOCK_EXPORT: i32 = 5;
    pub const STRUCTURE_REDSTONE_SAVE_MODE_MEMORY: i32 = 0;
    pub const STRUCTURE_REDSTONE_SAVE_MODE_DISK: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureBlockUpdate {
    pub position: BlockPos,
    pub structure_name: String,
    pub filtered_structure_name: Option<String>,
    pub data_field: String,
    pub include_players: bool,
    pub show_bounding_box: bool,
    pub structure_block_type: i32,
    pub settings: StructureSettings,
    pub redstone_save_mode: u8,
    pub should_trigger: bool,
    pub waterlogged: bool,
    pub keep_structure_void: bool,
}

impl Packet for StructureBlockUpdate {
    const ID: u32 = 90;
}

impl Wire for StructureBlockUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.string(&mut self.structure_name)?;
        io.optional(&mut self.filtered_structure_name, |v, io| io.string(v))?;
        io.string(&mut self.data_field)?;
        io.bool(&mut self.include_players)?;
        io.bool(&mut self.show_bounding_box)?;
        io.var_i32(&mut self.structure_block_type)?;
        self.settings.marshal(io)?;
        io.u8(&mut self.redstone_save_mode)?;
        io.bool(&mut self.should_trigger)?;
        io.bool(&mut self.waterlogged)?;
        io.bool(&mut self.keep_structure_void)?;
        Ok(())
    }
}
