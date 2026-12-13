use crate::protocol::*;

pub mod constants {
    pub const MOB_EFFECT_ADD: i32 = 1;
    pub const MOB_EFFECT_MODIFY: i32 = 2;
    pub const MOB_EFFECT_REMOVE: i32 = 3;
    pub const EFFECT_SPEED: i32 = 1;
    pub const EFFECT_SLOWNESS: i32 = 2;
    pub const EFFECT_HASTE: i32 = 3;
    pub const EFFECT_MINING_FATIGUE: i32 = 4;
    pub const EFFECT_STRENGTH: i32 = 5;
    pub const EFFECT_INSTANT_HEALTH: i32 = 6;
    pub const EFFECT_INSTANT_DAMAGE: i32 = 7;
    pub const EFFECT_JUMP_BOOST: i32 = 8;
    pub const EFFECT_NAUSEA: i32 = 9;
    pub const EFFECT_REGENERATION: i32 = 10;
    pub const EFFECT_RESISTANCE: i32 = 11;
    pub const EFFECT_FIRE_RESISTANCE: i32 = 12;
    pub const EFFECT_WATER_BREATHING: i32 = 13;
    pub const EFFECT_INVISIBILITY: i32 = 14;
    pub const EFFECT_BLINDNESS: i32 = 15;
    pub const EFFECT_NIGHT_VISION: i32 = 16;
    pub const EFFECT_HUNGER: i32 = 17;
    pub const EFFECT_WEAKNESS: i32 = 18;
    pub const EFFECT_POISON: i32 = 19;
    pub const EFFECT_WITHER: i32 = 20;
    pub const EFFECT_HEALTH_BOOST: i32 = 21;
    pub const EFFECT_ABSORPTION: i32 = 22;
    pub const EFFECT_SATURATION: i32 = 23;
    pub const EFFECT_LEVITATION: i32 = 24;
    pub const EFFECT_FATAL_POISON: i32 = 25;
    pub const EFFECT_CONDUIT_POWER: i32 = 26;
    pub const EFFECT_SLOW_FALLING: i32 = 27;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobEffect {
    pub entity_runtime_id: u64,
    pub operation: u8,
    pub effect_type: i32,
    pub amplifier: i32,
    pub particles: bool,
    pub duration: i32,
    pub tick: u64,
    pub ambient: bool,
}

impl Packet for MobEffect {
    const ID: u32 = 28;
}

impl Wire for MobEffect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.operation)?;
        io.var_i32(&mut self.effect_type)?;
        io.var_i32(&mut self.amplifier)?;
        io.bool(&mut self.particles)?;
        io.var_i32(&mut self.duration)?;
        io.var_u64(&mut self.tick)?;
        io.bool(&mut self.ambient)?;
        Ok(())
    }
}
