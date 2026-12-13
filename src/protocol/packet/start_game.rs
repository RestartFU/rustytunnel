use crate::protocol::*;

pub mod constants {
    pub const SPAWN_BIOME_TYPE_DEFAULT: i32 = 0;
    pub const SPAWN_BIOME_TYPE_USER_DEFINED: i32 = 1;
    pub const XBL_BROADCAST_MODE_NO_MULTI_PLAY: i32 = 0;
    pub const XBL_BROADCAST_MODE_INVITE_ONLY: i32 = 1;
    pub const XBL_BROADCAST_MODE_FRIENDS_ONLY: i32 = 2;
    pub const XBL_BROADCAST_MODE_FRIENDS_OF_FRIENDS: i32 = 3;
    pub const XBL_BROADCAST_MODE_PUBLIC: i32 = 4;
    pub const CHAT_RESTRICTION_LEVEL_NONE: i32 = 0;
    pub const CHAT_RESTRICTION_LEVEL_DROPPED: i32 = 1;
    pub const CHAT_RESTRICTION_LEVEL_DISABLED: i32 = 2;
    pub const EDITOR_WORLD_TYPE_NOT_EDITOR: i32 = 0;
    pub const EDITOR_WORLD_TYPE_PROJECT: i32 = 1;
    pub const EDITOR_WORLD_TYPE_TEST_LEVEL: i32 = 2;
    pub const EDITOR_WORLD_TYPE_REALMS_UPLOAD: i32 = 3;
    pub const EDITOR_LEVEL_MIGRATION_VERSION_LEGACY: i32 = 0;
    pub const EDITOR_LEVEL_MIGRATION_VERSION_EDITOR_ACHIEVEMENTS: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartGame {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub player_game_mode: i32,
    pub player_position: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub world_seed: i64,
    pub spawn_biome_type: i16,
    pub user_defined_biome_name: String,
    pub dimension: i32,
    pub generator: i32,
    pub world_game_mode: i32,
    pub hardcore: bool,
    pub difficulty: i32,
    pub world_spawn: BlockPos,
    pub achievements_disabled: bool,
    pub editor_world_type: i32,
    pub created_in_editor: bool,
    pub exported_from_editor: bool,
    pub editor_level_migration_version: i8,
    pub server_editor_connection_policy: i32,
    pub allow_anonymous_block_drops_in_editor_worlds: bool,
    pub day_cycle_lock_time: i32,
    pub education_edition_offer: u32,
    pub education_features_enabled: bool,
    pub education_product_id: String,
    pub rain_level: f32,
    pub lightning_level: f32,
    pub confirmed_platform_locked_content: bool,
    pub multi_player_game: bool,
    pub lan_broadcast_enabled: bool,
    pub xbl_broadcast_mode: i32,
    pub platform_broadcast_mode: i32,
    pub commands_enabled: bool,
    pub texture_pack_required: bool,
    pub game_rules: Vec<GameRule>,
    pub experiments: Vec<ExperimentData>,
    pub experiments_previously_toggled: bool,
    pub bonus_chest_enabled: bool,
    pub start_with_map_enabled: bool,
    pub player_permissions: u8,
    pub server_chunk_tick_radius: i32,
    pub has_locked_behaviour_pack: bool,
    pub has_locked_texture_pack: bool,
    pub from_locked_world_template: bool,
    pub msa_gamer_tags_only: bool,
    pub from_world_template: bool,
    pub world_template_settings_locked: bool,
    pub only_spawn_v1_villagers: bool,
    pub persona_disabled: bool,
    pub custom_skins_disabled: bool,
    pub emote_chat_muted: bool,
    pub base_game_version: String,
    pub limited_world_width: i32,
    pub limited_world_depth: i32,
    pub new_nether: bool,
    pub education_shared_resource_uri: EducationSharedResourceURI,
    pub force_experimental_gameplay: Option<bool>,
    pub level_id: String,
    pub world_name: String,
    pub template_content_identity: String,
    pub trial: bool,
    pub player_movement_settings: PlayerMovementSettings,
    pub time: i64,
    pub enchantment_seed: i32,
    pub blocks: Vec<BlockEntry>,
    pub multi_player_correlation_id: String,
    pub server_authoritative_inventory: bool,
    pub game_version: String,
    pub property_data: Compound,
    pub server_block_state_checksum: u64,
    pub client_side_generation: bool,
    pub world_template_id: Uuid,
    pub chat_restriction_level: u8,
    pub disable_player_interactions: bool,
    pub use_block_network_id_hashes: bool,
    pub server_authoritative_sound: bool,
    pub server_join_information: Option<ServerJoinInformation>,
    pub server_id: String,
    pub scenario_id: String,
    pub world_id: String,
    pub owner_id: String,
}

impl Packet for StartGame {
    const ID: u32 = 11;
}

impl Wire for StartGame {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.var_i32(&mut self.player_game_mode)?;
        io.vec3(&mut self.player_position)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.i64(&mut self.world_seed)?;
        io.i16(&mut self.spawn_biome_type)?;
        io.string(&mut self.user_defined_biome_name)?;
        io.var_i32(&mut self.dimension)?;
        io.var_i32(&mut self.generator)?;
        io.var_i32(&mut self.world_game_mode)?;
        io.bool(&mut self.hardcore)?;
        io.var_i32(&mut self.difficulty)?;
        io.block_pos(&mut self.world_spawn)?;
        io.bool(&mut self.achievements_disabled)?;
        io.var_i32(&mut self.editor_world_type)?;
        io.bool(&mut self.created_in_editor)?;
        io.bool(&mut self.exported_from_editor)?;
        io.i8(&mut self.editor_level_migration_version)?;
        io.var_i32(&mut self.day_cycle_lock_time)?;
        io.var_u32(&mut self.education_edition_offer)?;
        io.bool(&mut self.education_features_enabled)?;
        io.string(&mut self.education_product_id)?;
        io.f32(&mut self.rain_level)?;
        io.f32(&mut self.lightning_level)?;
        io.bool(&mut self.confirmed_platform_locked_content)?;
        io.bool(&mut self.multi_player_game)?;
        io.bool(&mut self.lan_broadcast_enabled)?;
        io.var_i32(&mut self.xbl_broadcast_mode)?;
        io.var_i32(&mut self.platform_broadcast_mode)?;
        io.bool(&mut self.commands_enabled)?;
        io.bool(&mut self.texture_pack_required)?;
        io.slice(&mut self.game_rules, |v, io| v.marshal(io))?;
        io.slice_u32(&mut self.experiments, Wire::marshal)?;
        io.bool(&mut self.experiments_previously_toggled)?;
        io.bool(&mut self.bonus_chest_enabled)?;
        io.bool(&mut self.start_with_map_enabled)?;
        io.u8(&mut self.player_permissions)?;
        io.i32(&mut self.server_chunk_tick_radius)?;
        io.bool(&mut self.has_locked_behaviour_pack)?;
        io.bool(&mut self.has_locked_texture_pack)?;
        io.bool(&mut self.from_locked_world_template)?;
        io.bool(&mut self.msa_gamer_tags_only)?;
        io.bool(&mut self.from_world_template)?;
        io.bool(&mut self.world_template_settings_locked)?;
        io.bool(&mut self.only_spawn_v1_villagers)?;
        io.bool(&mut self.persona_disabled)?;
        io.bool(&mut self.custom_skins_disabled)?;
        io.bool(&mut self.emote_chat_muted)?;
        io.string(&mut self.base_game_version)?;
        io.i32(&mut self.limited_world_width)?;
        io.i32(&mut self.limited_world_depth)?;
        io.bool(&mut self.new_nether)?;
        self.education_shared_resource_uri.marshal(io)?;
        io.optional(&mut self.force_experimental_gameplay, |v, io| io.bool(v))?;
        io.u8(&mut self.chat_restriction_level)?;
        io.bool(&mut self.disable_player_interactions)?;
        io.var_i32(&mut self.server_editor_connection_policy)?;
        io.bool(&mut self.allow_anonymous_block_drops_in_editor_worlds)?;
        io.string(&mut self.level_id)?;
        io.string(&mut self.world_name)?;
        io.string(&mut self.template_content_identity)?;
        io.bool(&mut self.trial)?;
        self.player_movement_settings.marshal(io)?;
        io.i64(&mut self.time)?;
        io.var_i32(&mut self.enchantment_seed)?;
        io.slice(&mut self.blocks, Wire::marshal)?;
        io.string(&mut self.multi_player_correlation_id)?;
        io.bool(&mut self.server_authoritative_inventory)?;
        io.string(&mut self.game_version)?;
        io.nbt(&mut self.property_data)?;
        io.u64(&mut self.server_block_state_checksum)?;
        io.uuid(&mut self.world_template_id)?;
        io.bool(&mut self.client_side_generation)?;
        io.bool(&mut self.use_block_network_id_hashes)?;
        io.bool(&mut self.server_authoritative_sound)?;
        io.optional(&mut self.server_join_information, Wire::marshal)?;
        io.string(&mut self.server_id)?;
        io.string(&mut self.scenario_id)?;
        io.string(&mut self.world_id)?;
        io.string(&mut self.owner_id)?;
        Ok(())
    }
}
