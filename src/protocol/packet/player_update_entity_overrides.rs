use crate::protocol::*;

pub mod constants {
    pub const PLAYER_UPDATE_ENTITY_OVERRIDES_TYPE_CLEAR_ALL: i32 = 0;
    pub const PLAYER_UPDATE_ENTITY_OVERRIDES_TYPE_REMOVE: i32 = 1;
    pub const PLAYER_UPDATE_ENTITY_OVERRIDES_TYPE_INT: i32 = 2;
    pub const PLAYER_UPDATE_ENTITY_OVERRIDES_TYPE_FLOAT: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerUpdateEntityOverrides {
    pub entity_unique_id: i64,
    pub property_index: u32,
    pub kind: u32,
    pub int_value: i32,
    pub float_value: f32,
}

impl Packet for PlayerUpdateEntityOverrides {
    const ID: u32 = 325;
}

impl Wire for PlayerUpdateEntityOverrides {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u32(&mut self.property_index)?;
        io.var_u32(&mut self.kind)?;
        io.variant(
            self.kind,
            &[
                "clearoverrides",
                "removeoverride",
                "setintoverride",
                "setfloatoverride",
            ],
        )?;
        match self.kind {
            2 => io.i32(&mut self.int_value)?,
            3 => io.f32(&mut self.float_value)?,
            _ => {}
        }
        Ok(())
    }
}
