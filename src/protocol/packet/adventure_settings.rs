use crate::protocol::*;

pub mod constants {
    pub const ADVENTURE_FLAG_WORLD_IMMUTABLE: i32 = 1;
    pub const ADVENTURE_SETTINGS_FLAGS_NO_PV_M: i32 = 2;
    pub const ADVENTURE_SETTINGS_FLAGS_NO_MV_P: i32 = 4;
    pub const ADVENTURE_SETTINGS_FLAGS_UNUSED: i32 = 8;
    pub const ADVENTURE_SETTINGS_FLAGS_SHOW_NAME_TAGS: i32 = 16;
    pub const ADVENTURE_FLAG_AUTO_JUMP: i32 = 32;
    pub const ADVENTURE_FLAG_ALLOW_FLIGHT: i32 = 64;
    pub const ADVENTURE_FLAG_NO_CLIP: i32 = 128;
    pub const ADVENTURE_FLAG_WORLD_BUILDER: i32 = 256;
    pub const ADVENTURE_FLAG_FLYING: i32 = 512;
    pub const ADVENTURE_FLAG_MUTED: i32 = 1024;
    pub const ACTION_PERMISSION_MINE: i32 = 1;
    pub const ACTION_PERMISSION_DOORS_AND_SWITCHES: i32 = 2;
    pub const ACTION_PERMISSION_OPEN_CONTAINERS: i32 = 4;
    pub const ACTION_PERMISSION_ATTACK_PLAYERS: i32 = 8;
    pub const ACTION_PERMISSION_ATTACK_MOBS: i32 = 16;
    pub const ACTION_PERMISSION_OPERATOR: i32 = 32;
    pub const ACTION_PERMISSION_TELEPORT: i32 = 64;
    pub const ACTION_PERMISSION_BUILD: i32 = 128;
    pub const ACTION_PERMISSION_DEFAULT: i32 = 256;
    pub const PERMISSION_LEVEL_VISITOR: i32 = 0;
    pub const PERMISSION_LEVEL_MEMBER: i32 = 1;
    pub const PERMISSION_LEVEL_OPERATOR: i32 = 2;
    pub const PERMISSION_LEVEL_CUSTOM: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdventureSettings {
    pub flags: u32,
    pub command_permission_level: u32,
    pub action_permissions: u32,
    pub permission_level: u32,
    pub custom_stored_permissions: u32,
    pub player_unique_id: i64,
}

impl Packet for AdventureSettings {
    const ID: u32 = 55;
}

impl Wire for AdventureSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.flags)?;
        io.var_u32(&mut self.command_permission_level)?;
        io.var_u32(&mut self.action_permissions)?;
        io.var_u32(&mut self.permission_level)?;
        io.var_u32(&mut self.custom_stored_permissions)?;
        io.i64(&mut self.player_unique_id)?;
        Ok(())
    }
}
