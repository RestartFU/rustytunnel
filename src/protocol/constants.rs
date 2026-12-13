pub use super::data::ability::constants::{
    ABILITY_BASE_FLY_SPEED, ABILITY_BASE_VERTICAL_FLY_SPEED, ABILITY_BASE_WALK_SPEED,
    ABILITY_LAYER_TYPE_BASE, ABILITY_LAYER_TYPE_COMMANDS, ABILITY_LAYER_TYPE_CUSTOM_CACHE,
    ABILITY_LAYER_TYPE_EDITOR, ABILITY_LAYER_TYPE_LOADING_SCREEN, ABILITY_LAYER_TYPE_SPECTATOR,
};
pub use super::data::attribute::constants::*;
pub use super::data::attribute_layer::constants::*;
pub use super::data::audio_content::constants::*;
pub use super::data::biome::constants::*;
pub use super::data::camera::constants::*;
pub use super::data::clock::constants::*;
pub use super::data::command::constants::*;
pub use super::data::container::constants::*;
pub use super::data::creative::constants::*;
pub use super::data::data_store::constants::*;
pub use super::data::entity_link::constants::*;
pub use super::data::entity_metadata::constants::*;
pub use super::data::events::constants::*;
pub use super::data::furnace::constants::*;
pub use super::data::graphics::constants::*;
pub use super::data::inventory::constants::{
    CLIENT_COOLDOWN_STATE_OFF, CLIENT_COOLDOWN_STATE_ON, CLIENT_PREDICTION_FAILURE,
    CLIENT_PREDICTION_SUCCESS, HAND_SLOT_MAIN_HAND, HAND_SLOT_OFF_HAND,
    INVENTORY_ACTION_SOURCE_CONTAINER, INVENTORY_ACTION_SOURCE_CREATIVE,
    INVENTORY_ACTION_SOURCE_TODO, INVENTORY_ACTION_SOURCE_WORLD, RELEASE_ITEM_ACTION_CONSUME,
    RELEASE_ITEM_ACTION_RELEASE, TRIGGER_TYPE_PLAYER_INPUT, TRIGGER_TYPE_SIMULATION_TICK,
    TRIGGER_TYPE_UNKNOWN, USE_ITEM_ACTION_BREAK_BLOCK, USE_ITEM_ACTION_CLICK_AIR,
    USE_ITEM_ACTION_CLICK_BLOCK, USE_ITEM_ACTION_USE_AS_ATTACK, USE_ITEM_ON_ENTITY_ACTION_ATTACK,
    USE_ITEM_ON_ENTITY_ACTION_INTERACT, WINDOW_ID_ARMOUR, WINDOW_ID_INVENTORY, WINDOW_ID_OFF_HAND,
    WINDOW_IDUI,
};
pub use super::data::item::constants::*;
pub use super::data::item_descriptor::constants::*;
pub use super::data::item_stack::constants::*;
pub use super::data::map::constants::*;
pub use super::data::memory_category::constants::*;
pub use super::data::player::constants::*;
pub use super::data::recipe::constants::*;
pub use super::data::resource_pack::constants::*;
pub use super::data::scoreboard::constants::*;
pub use super::data::shape::constants::*;
pub use super::data::skin::constants::*;
pub use super::data::sound::constants::*;
pub use super::data::structure::constants::*;
pub use super::data::sub_chunk::constants::*;
pub use super::data::waypoint::constants::*;
pub use super::data::world::constants::*;
pub use super::packet::actor_event::constants::*;
pub use super::packet::adventure_settings::constants::*;
pub use super::packet::agent_action::constants::*;
pub use super::packet::animate::constants::*;
pub use super::packet::block_event::constants::*;
pub use super::packet::book_edit::constants::*;
pub use super::packet::boss_event::constants::*;
pub use super::packet::camera_aim_assist::constants::*;
pub use super::packet::camera_aim_assist_presets::constants::*;
pub use super::packet::camera_shake::constants::*;
pub use super::packet::change_dimension::constants::*;
pub use super::packet::client_bound_control_scheme_set::constants::*;
pub use super::packet::client_bound_debug_renderer::constants::*;
pub use super::packet::client_camera_aim_assist::constants::*;
pub use super::packet::clientbound_matchmaking_state::constants::*;
pub use super::packet::clientbound_texture_shift::constants::*;
pub use super::packet::code_builder_source::constants::*;
pub use super::packet::command_block_update::constants::*;
pub use super::packet::command_output::constants::*;
pub use super::packet::completed_using_item::constants::*;
pub use super::packet::container_set_data::constants::*;
pub use super::packet::correct_player_move_prediction::constants::*;
pub use super::packet::disconnect::constants::*;
pub use super::packet::emote::constants::*;
pub use super::packet::game_test_request::constants::*;
pub use super::packet::interact::constants::*;
pub use super::packet::inventory_transaction::constants::*;
pub use super::packet::lab_table::constants::*;
pub use super::packet::lesson_progress::constants::*;
pub use super::packet::level_event::constants::*;
pub use super::packet::level_sound_event::constants::*;
pub use super::packet::mob_effect::constants::*;
pub use super::packet::modal_form_response::constants::*;
pub use super::packet::move_actor_absolute::constants::*;
pub use super::packet::move_player::constants::*;
pub use super::packet::movement_effect::constants::*;
pub use super::packet::multi_player_settings::constants::*;
pub use super::packet::network_settings::constants::*;
pub use super::packet::npc_dialogue::constants::*;
pub use super::packet::npc_request::constants::*;
pub use super::packet::packet_violation_warning::constants::*;
pub use super::packet::photo_transfer::constants::*;
pub use super::packet::play_status::constants::*;
pub use super::packet::player_armour_damage::constants::*;
pub use super::packet::player_auth_input::constants::*;
pub use super::packet::player_location::constants::*;
pub use super::packet::player_update_entity_overrides::constants::*;
pub use super::packet::player_video_capture::constants::*;
pub use super::packet::position_tracking_db_client_request::constants::*;
pub use super::packet::position_tracking_db_server_broadcast::constants::*;
pub use super::packet::request_ability::constants::*;
pub use super::packet::resource_pack_client_response::constants::*;
pub use super::packet::resource_pack_data_info::constants::*;
pub use super::packet::resource_pack_stack::constants::*;
pub use super::packet::respawn::constants::*;
pub use super::packet::send_party_destination_cookie::constants::*;
pub use super::packet::server_bound_loading_screen::constants::*;
pub use super::packet::serverbound_cursor_item_drag::constants::*;
pub use super::packet::serverbound_data_driven_screen_closed::constants::*;
pub use super::packet::set_display_objective::constants::*;
pub use super::packet::set_hud::constants::*;
pub use super::packet::set_player_furnace_options::constants::*;
pub use super::packet::set_player_game_type::constants::*;
pub use super::packet::set_player_inventory_options::constants::*;
pub use super::packet::set_scoreboard_identity::constants::*;
pub use super::packet::set_spawn_position::constants::*;
pub use super::packet::set_title::constants::*;
pub use super::packet::show_credits::constants::*;
pub use super::packet::show_store_offer::constants::*;
pub use super::packet::simple_event::constants::*;
pub use super::packet::simulation_type::constants::*;
pub use super::packet::start_game::constants::*;
pub use super::packet::structure_block_update::constants::*;
pub use super::packet::structure_template_data_request::constants::*;
pub use super::packet::structure_template_data_response::constants::*;
pub use super::packet::text::constants::*;
pub use super::packet::unlocked_recipes::constants::*;
pub use super::packet::update_block::constants::*;
pub use super::packet::update_block_synced::constants::*;
pub use super::packet::update_client_input_locks::constants::*;
pub use super::packet::update_client_options::constants::*;
pub use super::packet::update_soft_enum::constants::*;
pub use super::packet::virtual_container_close::constants::*;
pub const DEVICE_ANDROID: i32 = 1;
pub const DEVICE_IOS: i32 = 2;
pub const DEVICE_OSX: i32 = 3;
pub const DEVICE_FIRE_OS: i32 = 4;
pub const DEVICE_GEAR_VR: i32 = 5;
pub const DEVICE_HOLOLENS: i32 = 6;
pub const DEVICE_WIN10: i32 = 7;
pub const DEVICE_WIN32: i32 = 8;
pub const DEVICE_DEDICATED: i32 = 9;
pub const DEVICE_TVOS: i32 = 10;
pub const DEVICE_ORBIS: i32 = 11;
pub const DEVICE_NX: i32 = 12;
pub const DEVICE_XBOX: i32 = 13;
pub const DEVICE_WP: i32 = 14;
pub const DEVICE_LINUX: i32 = 15;
pub const DEVICE_UNKNOWN: i32 = -1;

pub const ABILITY_PRIVILEGED_BUILDER: i32 =
    super::data::ability::constants::ABILITY_PRIVILEGED_BUILDER as i32;
pub const ABILITY_VERTICAL_FLY_SPEED: i32 =
    super::data::ability::constants::ABILITY_VERTICAL_FLY_SPEED as i32;
