use crate::protocol::*;

pub mod constants {
    pub const CODE_BUILDER_OPERATION_NONE: i32 = 0;
    pub const CODE_BUILDER_OPERATION_GET: i32 = 1;
    pub const CODE_BUILDER_OPERATION_SET: i32 = 2;
    pub const CODE_BUILDER_OPERATION_RESET: i32 = 3;
    pub const CODE_BUILDER_CATEGORY_NONE: i32 = 0;
    pub const CODE_BUILDER_CATEGORY_STATUS: i32 = 1;
    pub const CODE_BUILDER_CATEGORY_INSTANTIATION: i32 = 2;
    pub const CODE_BUILDER_STATUS_NONE: i32 = 0;
    pub const CODE_BUILDER_STATUS_NOT_STARTED: i32 = 1;
    pub const CODE_BUILDER_STATUS_IN_PROGRESS: i32 = 2;
    pub const CODE_BUILDER_STATUS_PAUSED: i32 = 3;
    pub const CODE_BUILDER_STATUS_ERROR: i32 = 4;
    pub const CODE_BUILDER_STATUS_SUCCEEDED: i32 = 5;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilderSource {
    pub operation: u8,
    pub category: u8,
    pub code_status: u8,
}

impl Packet for CodeBuilderSource {
    const ID: u32 = 178;
}

impl Wire for CodeBuilderSource {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.operation)?;
        io.u8(&mut self.category)?;
        io.u8(&mut self.code_status)?;
        Ok(())
    }
}
