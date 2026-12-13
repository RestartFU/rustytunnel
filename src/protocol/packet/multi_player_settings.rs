use crate::protocol::*;

pub mod constants {
    pub const ENABLE_MULTI_PLAYER: i32 = 0;
    pub const DISABLE_MULTI_PLAYER: i32 = 1;
    pub const REFRESH_JOIN_CODE: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiPlayerSettings {
    pub action_type: i32,
}

impl Packet for MultiPlayerSettings {
    const ID: u32 = 139;
}

impl Wire for MultiPlayerSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action_type)?;
        Ok(())
    }
}
