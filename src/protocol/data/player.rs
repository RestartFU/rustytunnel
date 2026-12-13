use crate::protocol::*;

pub mod constants {
    pub const PLAYER_LIST_ACTION_ADD: i32 = 0;
    pub const PLAYER_LIST_ACTION_REMOVE: i32 = 1;
    pub const PLAYER_ACTION_START_BREAK: i32 = 0;
    pub const PLAYER_ACTION_ABORT_BREAK: i32 = 1;
    pub const PLAYER_ACTION_STOP_BREAK: i32 = 2;
    pub const PLAYER_ACTION_GET_UPDATED_BLOCK: i32 = 3;
    pub const PLAYER_ACTION_DROP_ITEM: i32 = 4;
    pub const PLAYER_ACTION_START_SLEEPING: i32 = 5;
    pub const PLAYER_ACTION_STOP_SLEEPING: i32 = 6;
    pub const PLAYER_ACTION_RESPAWN: i32 = 7;
    pub const PLAYER_ACTION_JUMP: i32 = 8;
    pub const PLAYER_ACTION_START_SPRINT: i32 = 9;
    pub const PLAYER_ACTION_STOP_SPRINT: i32 = 10;
    pub const PLAYER_ACTION_START_SNEAK: i32 = 11;
    pub const PLAYER_ACTION_STOP_SNEAK: i32 = 12;
    pub const PLAYER_ACTION_CREATIVE_PLAYER_DESTROY_BLOCK: i32 = 13;
    pub const PLAYER_ACTION_DIMENSION_CHANGE_DONE: i32 = 14;
    pub const PLAYER_ACTION_START_GLIDE: i32 = 15;
    pub const PLAYER_ACTION_STOP_GLIDE: i32 = 16;
    pub const PLAYER_ACTION_BUILD_DENIED: i32 = 17;
    pub const PLAYER_ACTION_CRACK_BREAK: i32 = 18;
    pub const PLAYER_ACTION_CHANGE_SKIN: i32 = 19;
    pub const PLAYER_ACTION_SET_ENCHANTMENT_SEED: i32 = 20;
    pub const PLAYER_ACTION_START_SWIMMING: i32 = 21;
    pub const PLAYER_ACTION_STOP_SWIMMING: i32 = 22;
    pub const PLAYER_ACTION_START_SPIN_ATTACK: i32 = 23;
    pub const PLAYER_ACTION_STOP_SPIN_ATTACK: i32 = 24;
    pub const PLAYER_ACTION_INTERACT_WITH_BLOCK: i32 = 25;
    pub const PLAYER_ACTION_PREDICT_DESTROY_BLOCK: i32 = 26;
    pub const PLAYER_ACTION_CONTINUE_DESTROY_BLOCK: i32 = 27;
    pub const PLAYER_ACTION_START_ITEM_USE_ON: i32 = 28;
    pub const PLAYER_ACTION_STOP_ITEM_USE_ON: i32 = 29;
    pub const PLAYER_ACTION_HANDLED_TELEPORT: i32 = 30;
    pub const PLAYER_ACTION_MISSED_SWING: i32 = 31;
    pub const PLAYER_ACTION_START_CRAWLING: i32 = 32;
    pub const PLAYER_ACTION_STOP_CRAWLING: i32 = 33;
    pub const PLAYER_ACTION_START_FLYING: i32 = 34;
    pub const PLAYER_ACTION_STOP_FLYING: i32 = 35;
    pub const PLAYER_ACTION_RECEIVED_SERVER_DATA: i32 = 36;
    pub const PLAYER_ACTION_START_USING_ITEM: i32 = 37;
    pub const PLAYER_ACTION_SWAP_OFFHAND: i32 = 38;
    pub const PLAYER_ACTION_COUNT: i32 = 39;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerListEntry {
    pub action_type: u8,
    pub uuid: Uuid,
    pub entity_unique_id: i64,
    pub username: String,
    pub xuid: String,
    pub play_fab_id: String,
    pub platform_chat_id: String,
    pub build_platform: i32,
    pub skin: Skin,
    pub teacher: bool,
    pub host: bool,
    pub sub_client: bool,
    pub player_colour: Rgba,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerMovementSettings {
    pub rewind_history_size: i32,
    pub server_authoritative_block_breaking: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerBlockAction {
    pub action: i32,
    pub block_pos: BlockPos,
    pub face: i32,
}

impl Wire for PlayerBlockAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action)?;
        io.block_pos(&mut self.block_pos)?;
        io.var_i32(&mut self.face)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerArmourDamageEntry {
    pub armour_slot: i32,
    pub damage: i16,
}

impl Wire for PlayerArmourDamageEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.armour_slot)?;
        io.i16(&mut self.damage)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeleportData {
    pub teleport_cause: i32,
    pub teleport_source_entity_type: i32,
}

impl Wire for TeleportData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.teleport_cause)?;
        io.i32(&mut self.teleport_source_entity_type)?;
        Ok(())
    }
}

impl Wire for PlayerListEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut variant = u32::from(self.action_type == 0);
        io.var_u32(&mut variant)?;
        io.u8(&mut self.action_type)?;
        ensure!(variant <= 1, "invalid player list action");
        self.action_type = 1 - variant as u8;
        io.uuid(&mut self.uuid)?;
        if variant == 0 {
            return Ok(());
        }
        io.var_i64(&mut self.entity_unique_id)?;
        io.string(&mut self.username)?;
        io.string(&mut self.xuid)?;
        io.string(&mut self.play_fab_id)?;
        io.string(&mut self.platform_chat_id)?;
        io.i32(&mut self.build_platform)?;
        self.skin.marshal(io)?;
        io.bool(&mut self.teacher)?;
        io.bool(&mut self.host)?;
        io.bool(&mut self.sub_client)?;
        io.be_argb(&mut self.player_colour)?;
        Ok(())
    }
}

impl Wire for PlayerMovementSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.rewind_history_size)?;
        io.bool(&mut self.server_authoritative_block_breaking)?;
        Ok(())
    }
}
