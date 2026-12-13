use crate::protocol::*;

pub mod constants {
    pub const STRUCTURE_TEMPLATE_REQUEST_EXPORT_FROM_SAVE: i32 = 1;
    pub const STRUCTURE_TEMPLATE_REQUEST_EXPORT_FROM_LOAD: i32 = 2;
    pub const STRUCTURE_TEMPLATE_REQUEST_QUERY_SAVED_STRUCTURE: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureTemplateDataRequest {
    pub structure_name: String,
    pub position: BlockPos,
    pub settings: StructureSettings,
    pub request_type: u8,
}

impl Packet for StructureTemplateDataRequest {
    const ID: u32 = 132;
}

impl Wire for StructureTemplateDataRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.structure_name)?;
        io.block_pos(&mut self.position)?;
        self.settings.marshal(io)?;
        io.u8(&mut self.request_type)?;
        Ok(())
    }
}
