use crate::protocol::*;

pub mod constants {
    pub const SOFT_ENUM_ACTION_ADD: i32 = 0;
    pub const SOFT_ENUM_ACTION_REMOVE: i32 = 1;
    pub const SOFT_ENUM_ACTION_SET: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSoftEnum {
    pub enum_type: String,
    pub options: Vec<String>,
    pub action_type: u8,
}

impl Packet for UpdateSoftEnum {
    const ID: u32 = 114;
}

impl Wire for UpdateSoftEnum {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.enum_type)?;
        io.slice(&mut self.options, |v, io| io.string(v))?;
        io.u8(&mut self.action_type)?;
        Ok(())
    }
}
