use crate::protocol::*;

pub mod constants {
    pub const ANIMATE_ACTION_SWING_ARM: i32 = 1;
    pub const ANIMATE_ACTION_STOP_SLEEP: i32 = 3;
    pub const ANIMATE_ACTION_CRITICAL_HIT: i32 = 4;
    pub const ANIMATE_ACTION_MAGIC_CRITICAL_HIT: i32 = 5;
    pub const ANIMATE_SWING_SOURCE_NONE: i32 = 1;
    pub const ANIMATE_SWING_SOURCE_BUILD: i32 = 2;
    pub const ANIMATE_SWING_SOURCE_MINE: i32 = 3;
    pub const ANIMATE_SWING_SOURCE_INTERACT: i32 = 4;
    pub const ANIMATE_SWING_SOURCE_ATTACK: i32 = 5;
    pub const ANIMATE_SWING_SOURCE_USE_ITEM: i32 = 6;
    pub const ANIMATE_SWING_SOURCE_THROW_ITEM: i32 = 7;
    pub const ANIMATE_SWING_SOURCE_DROP_ITEM: i32 = 8;
    pub const ANIMATE_SWING_SOURCE_EVENT: i32 = 9;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animate {
    pub action_type: u8,
    pub entity_runtime_id: u64,
    pub data: f32,
    pub swing_source: u8,
    pub hand: u8,
}

impl Packet for Animate {
    const ID: u32 = 44;
}

impl Wire for Animate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.f32(&mut self.data)?;
        let mut present = self.swing_source != 0;
        io.bool(&mut present)?;
        if present {
            io.swing_sources(&mut self.swing_source)?;
        }
        io.u8(&mut self.hand)?;
        Ok(())
    }
}
