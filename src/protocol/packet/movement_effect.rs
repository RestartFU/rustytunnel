use crate::protocol::*;

pub mod constants {
    pub const MOVEMENT_EFFECT_TYPE_GLIDE_BOOST: i32 = 0;
    pub const MOVEMENT_EFFECT_TYPE_DOLPHIN_BOOST: i32 = 1;
    pub const MOVEMENT_EFFECT_TYPE_GEYSER_BOOST: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementEffect {
    pub entity_runtime_id: u64,
    pub kind: i32,
    pub duration: i32,
    pub tick: u64,
}

impl Packet for MovementEffect {
    const ID: u32 = 318;
}

impl Wire for MovementEffect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.var_i32(&mut self.kind)?;
        io.var_i32(&mut self.duration)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
