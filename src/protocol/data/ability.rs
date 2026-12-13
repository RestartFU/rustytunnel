use crate::protocol::*;

pub mod constants {
    pub const ABILITY_BASE_FLY_SPEED: f32 = 0.05;
    pub const ABILITY_BASE_WALK_SPEED: f32 = 0.1;
    pub const ABILITY_BASE_VERTICAL_FLY_SPEED: f32 = 1.0;
    pub const ABILITY_BUILD: u32 = 1 << 0;
    pub const ABILITY_MINE: u32 = 1 << 1;
    pub const ABILITY_DOORS_AND_SWITCHES: u32 = 1 << 2;
    pub const ABILITY_OPEN_CONTAINERS: u32 = 1 << 3;
    pub const ABILITY_ATTACK_PLAYERS: u32 = 1 << 4;
    pub const ABILITY_ATTACK_MOBS: u32 = 1 << 5;
    pub const ABILITY_OPERATOR_COMMANDS: u32 = 1 << 6;
    pub const ABILITY_TELEPORT: u32 = 1 << 7;
    pub const ABILITY_INVULNERABLE: u32 = 1 << 8;
    pub const ABILITY_FLYING: u32 = 1 << 9;
    pub const ABILITY_MAY_FLY: u32 = 1 << 10;
    pub const ABILITY_INSTANT_BUILD: u32 = 1 << 11;
    pub const ABILITY_LIGHTNING: u32 = 1 << 12;
    pub const ABILITY_FLY_SPEED: u32 = 1 << 13;
    pub const ABILITY_WALK_SPEED: u32 = 1 << 14;
    pub const ABILITY_MUTED: u32 = 1 << 15;
    pub const ABILITY_WORLD_BUILDER: u32 = 1 << 16;
    pub const ABILITY_NO_CLIP: u32 = 1 << 17;
    pub const ABILITY_PRIVILEGED_BUILDER: u32 = 1 << 18;
    pub const ABILITY_VERTICAL_FLY_SPEED: u32 = 1 << 19;
    pub const ABILITY_COUNT: u32 = 1 << 20;

    pub const ABILITY_LAYER_TYPE_CUSTOM_CACHE: i32 = 0;
    pub const ABILITY_LAYER_TYPE_BASE: i32 = 1;
    pub const ABILITY_LAYER_TYPE_SPECTATOR: i32 = 2;
    pub const ABILITY_LAYER_TYPE_COMMANDS: i32 = 3;
    pub const ABILITY_LAYER_TYPE_EDITOR: i32 = 4;
    pub const ABILITY_LAYER_TYPE_LOADING_SCREEN: i32 = 5;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AbilityData {
    pub entity_unique_id: i64,
    pub player_permissions: u8,
    pub command_permissions: u8,
    pub layers: Vec<AbilityLayer>,
}

impl Wire for AbilityData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.u8(&mut self.player_permissions)?;
        io.u8(&mut self.command_permissions)?;
        io.slice(&mut self.layers, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AbilityLayer {
    pub kind: u16,
    pub abilities: u32,
    pub values: u32,
    pub fly_speed: f32,
    pub vertical_fly_speed: f32,
    pub walk_speed: f32,
}

impl Wire for AbilityLayer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u16(&mut self.kind)?;
        io.u32(&mut self.abilities)?;
        io.u32(&mut self.values)?;
        io.f32(&mut self.fly_speed)?;
        io.f32(&mut self.vertical_fly_speed)?;
        io.f32(&mut self.walk_speed)?;
        Ok(())
    }
}
