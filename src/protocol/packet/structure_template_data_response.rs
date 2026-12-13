use crate::protocol::*;

pub mod constants {
    pub const STRUCTURE_TEMPLATE_RESPONSE_EXPORT: i32 = 1;
    pub const STRUCTURE_TEMPLATE_RESPONSE_QUERY: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureTemplateDataResponse {
    pub structure_name: String,
    pub success: bool,
    pub response_type: u8,
    pub structure_template: Compound,
}

impl Packet for StructureTemplateDataResponse {
    const ID: u32 = 133;
}

impl Wire for StructureTemplateDataResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.structure_name)?;
        io.bool(&mut self.success)?;
        if self.success {
            io.nbt(&mut self.structure_template)?;
        }
        io.u8(&mut self.response_type)?;
        Ok(())
    }
}
