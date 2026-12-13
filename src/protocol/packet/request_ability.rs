use crate::protocol::*;

pub mod constants {
    pub const ABILITY_BUILD: i32 = 0;
    pub const ABILITY_MINE: i32 = 1;
    pub const ABILITY_DOORS_AND_SWITCHES: i32 = 2;
    pub const ABILITY_OPEN_CONTAINERS: i32 = 3;
    pub const ABILITY_ATTACK_PLAYERS: i32 = 4;
    pub const ABILITY_ATTACK_MOBS: i32 = 5;
    pub const ABILITY_OPERATOR_COMMANDS: i32 = 6;
    pub const ABILITY_TELEPORT: i32 = 7;
    pub const ABILITY_INVULNERABLE: i32 = 8;
    pub const ABILITY_FLYING: i32 = 9;
    pub const ABILITY_MAY_FLY: i32 = 10;
    pub const ABILITY_INSTANT_BUILD: i32 = 11;
    pub const ABILITY_LIGHTNING: i32 = 12;
    pub const ABILITY_FLY_SPEED: i32 = 13;
    pub const ABILITY_WALK_SPEED: i32 = 14;
    pub const ABILITY_MUTED: i32 = 15;
    pub const ABILITY_WORLD_BUILDER: i32 = 16;
    pub const ABILITY_NO_CLIP: i32 = 17;
    pub const ABILITY_COUNT: i32 = 18;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestAbility {
    pub ability: i32,
    pub value: Value,
}

impl Packet for RequestAbility {
    const ID: u32 = 184;
}

impl Wire for RequestAbility {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.ability)?;
        io.ability_value(&mut self.value)?;
        Ok(())
    }
}
