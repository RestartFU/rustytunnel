use crate::protocol::*;

pub mod constants {
    pub const PLAY_MODE_NUM_MODES: i32 = PLAY_MODE_EXIT_LEVEL_LIVING_ROOM + 1;

    pub const INPUT_FLAG_ASCEND: i32 = 0;
    pub const INPUT_FLAG_DESCEND: i32 = 1;
    pub const INPUT_FLAG_NORTH_JUMP: i32 = 2;
    pub const INPUT_FLAG_JUMP_DOWN: i32 = 3;
    pub const INPUT_FLAG_SPRINT_DOWN: i32 = 4;
    pub const INPUT_FLAG_CHANGE_HEIGHT: i32 = 5;
    pub const INPUT_FLAG_JUMPING: i32 = 6;
    pub const INPUT_FLAG_AUTO_JUMPING_IN_WATER: i32 = 7;
    pub const INPUT_FLAG_SNEAKING: i32 = 8;
    pub const INPUT_FLAG_SNEAK_DOWN: i32 = 9;
    pub const INPUT_FLAG_UP: i32 = 10;
    pub const INPUT_FLAG_DOWN: i32 = 11;
    pub const INPUT_FLAG_LEFT: i32 = 12;
    pub const INPUT_FLAG_RIGHT: i32 = 13;
    pub const INPUT_FLAG_UP_LEFT: i32 = 14;
    pub const INPUT_FLAG_UP_RIGHT: i32 = 15;
    pub const INPUT_FLAG_WANT_UP: i32 = 16;
    pub const INPUT_FLAG_WANT_DOWN: i32 = 17;
    pub const INPUT_FLAG_WANT_DOWN_SLOW: i32 = 18;
    pub const INPUT_FLAG_WANT_UP_SLOW: i32 = 19;
    pub const INPUT_FLAG_SPRINTING: i32 = 20;
    pub const INPUT_FLAG_ASCEND_BLOCK: i32 = 21;
    pub const INPUT_FLAG_DESCEND_BLOCK: i32 = 22;
    pub const INPUT_FLAG_SNEAK_TOGGLE_DOWN: i32 = 23;
    pub const INPUT_FLAG_PERSIST_SNEAK: i32 = 24;
    pub const INPUT_FLAG_START_SPRINTING: i32 = 25;
    pub const INPUT_FLAG_STOP_SPRINTING: i32 = 26;
    pub const INPUT_FLAG_START_SNEAKING: i32 = 27;
    pub const INPUT_FLAG_STOP_SNEAKING: i32 = 28;
    pub const INPUT_FLAG_START_SWIMMING: i32 = 29;
    pub const INPUT_FLAG_STOP_SWIMMING: i32 = 30;
    pub const INPUT_FLAG_START_JUMPING: i32 = 31;
    pub const INPUT_FLAG_START_GLIDING: i32 = 32;
    pub const INPUT_FLAG_STOP_GLIDING: i32 = 33;
    pub const INPUT_FLAG_PERFORM_ITEM_INTERACTION: i32 = 34;
    pub const INPUT_FLAG_PERFORM_BLOCK_ACTIONS: i32 = 35;
    pub const INPUT_FLAG_PERFORM_ITEM_STACK_REQUEST: i32 = 36;
    pub const INPUT_FLAG_HANDLED_TELEPORT: i32 = 37;
    pub const INPUT_FLAG_EMOTING: i32 = 38;
    pub const INPUT_FLAG_MISSED_SWING: i32 = 39;
    pub const INPUT_FLAG_START_CRAWLING: i32 = 40;
    pub const INPUT_FLAG_STOP_CRAWLING: i32 = 41;
    pub const INPUT_FLAG_START_FLYING: i32 = 42;
    pub const INPUT_FLAG_STOP_FLYING: i32 = 43;
    pub const INPUT_FLAG_CLIENT_ACK_SERVER_DATA: i32 = 44;
    pub const INPUT_FLAG_CLIENT_PREDICTED_VEHICLE: i32 = 45;
    pub const INPUT_FLAG_PADDLING_LEFT: i32 = 46;
    pub const INPUT_FLAG_PADDLING_RIGHT: i32 = 47;
    pub const INPUT_FLAG_BLOCK_BREAKING_DELAY_ENABLED: i32 = 48;
    pub const INPUT_FLAG_HORIZONTAL_COLLISION: i32 = 49;
    pub const INPUT_FLAG_VERTICAL_COLLISION: i32 = 50;
    pub const INPUT_FLAG_DOWN_LEFT: i32 = 51;
    pub const INPUT_FLAG_DOWN_RIGHT: i32 = 52;
    pub const INPUT_FLAG_START_USING_ITEM: i32 = 53;
    pub const INPUT_FLAG_CAMERA_RELATIVE_MOVEMENT_ENABLED: i32 = 54;
    pub const INPUT_FLAG_ROT_CONTROLLED_BY_MOVE_DIRECTION: i32 = 55;
    pub const INPUT_FLAG_START_SPIN_ATTACK: i32 = 56;
    pub const INPUT_FLAG_STOP_SPIN_ATTACK: i32 = 57;
    pub const INPUT_FLAG_IS_HOTBAR_TOUCH_ONLY: i32 = 58;
    pub const INPUT_FLAG_JUMP_RELEASED_RAW: i32 = 59;
    pub const INPUT_FLAG_JUMP_PRESSED_RAW: i32 = 60;
    pub const INPUT_FLAG_JUMP_CURRENT_RAW: i32 = 61;
    pub const INPUT_FLAG_SNEAK_RELEASED_RAW: i32 = 62;
    pub const INPUT_FLAG_SNEAK_PRESSED_RAW: i32 = 63;
    pub const INPUT_FLAG_SNEAK_CURRENT_RAW: i32 = 64;
    pub const INPUT_FLAG_SWAP_OFFHAND: i32 = 65;
    pub const INPUT_FLAG_COUNT: i32 = 66;
    pub const INPUT_MODE_UNDEFINED: i32 = 0;
    pub const INPUT_MODE_MOUSE: i32 = 1;
    pub const INPUT_MODE_TOUCH: i32 = 2;
    pub const INPUT_MODE_GAME_PAD: i32 = 3;
    pub const INPUT_MODE_MOTION_CONTROLLER: i32 = 4;
    pub const INPUT_MODE_GAME_PAD_AND_MOUSE: i32 = 5;
    pub const INPUT_MODE_COUNT: i32 = 6;
    pub const PLAY_MODE_NORMAL: i32 = 0;
    pub const PLAY_MODE_TEASER: i32 = 1;
    pub const PLAY_MODE_SCREEN: i32 = 2;
    pub const PLAY_MODE_VIEWER: i32 = 3;
    pub const PLAY_MODE_REALITY: i32 = 4;
    pub const PLAY_MODE_PLACEMENT: i32 = 5;
    pub const PLAY_MODE_LIVING_ROOM: i32 = 6;
    pub const PLAY_MODE_EXIT_LEVEL: i32 = 7;
    pub const PLAY_MODE_EXIT_LEVEL_LIVING_ROOM: i32 = 8;
    pub const INTERACTION_MODEL_TOUCH: i32 = 0;
    pub const INTERACTION_MODEL_CROSSHAIR: i32 = 1;
    pub const INTERACTION_MODEL_CLASSIC: i32 = 2;
    pub const INTERACTION_MODEL_COUNT: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerAuthInput {
    pub pitch: f32,
    pub yaw: f32,
    pub position: Vec3,
    pub move_vector: Vec2,
    pub head_yaw: f32,
    pub input_data: InputFlags,
    pub input_mode: u32,
    pub play_mode: u32,
    pub interaction_model: i32,
    pub interact_pitch: f32,
    pub interact_yaw: f32,
    pub tick: u64,
    pub delta: Vec3,
    pub item_interaction_data: Option<UseItemTransactionData>,
    pub item_stack_request: Option<ItemStackRequestData>,
    pub block_actions: Option<Vec<PlayerBlockAction>>,
    pub vehicle_rotation: Option<Vec2>,
    pub client_predicted_vehicle: Option<i64>,
    pub analogue_move_vector: Vec2,
    pub camera_orientation: Vec3,
    pub raw_move_vector: Vec2,
}

impl Packet for PlayerAuthInput {
    const ID: u32 = 144;
}

impl Wire for PlayerAuthInput {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.vec3(&mut self.position)?;
        io.vec2(&mut self.move_vector)?;
        io.f32(&mut self.head_yaw)?;
        io.slice(&mut self.input_data, |v, io| io.var_i32(v))?;
        for (i, id) in self.input_data.iter().enumerate() {
            ensure!(
                (0..constants::INPUT_FLAG_COUNT).contains(id) && !self.input_data[..i].contains(id),
                "invalid or duplicate input flag"
            );
        }
        io.var_u32(&mut self.input_mode)?;
        io.var_u32(&mut self.play_mode)?;
        io.var_i32(&mut self.interaction_model)?;
        io.f32(&mut self.interact_pitch)?;
        io.f32(&mut self.interact_yaw)?;
        io.var_u64(&mut self.tick)?;
        io.vec3(&mut self.delta)?;
        io.optional(&mut self.item_interaction_data, |v, io| {
            io.player_inventory_action(v)
        })?;
        io.optional(&mut self.item_stack_request, Wire::marshal)?;
        io.optional(&mut self.block_actions, |v, io| io.slice(v, Wire::marshal))?;
        io.optional(&mut self.vehicle_rotation, |v, io| io.vec2(v))?;
        io.optional(&mut self.client_predicted_vehicle, |v, io| io.var_i64(v))?;
        io.vec2(&mut self.analogue_move_vector)?;
        io.vec3(&mut self.camera_orientation)?;
        io.vec2(&mut self.raw_move_vector)?;
        Ok(())
    }
}
