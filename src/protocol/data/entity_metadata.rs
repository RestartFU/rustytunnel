use crate::protocol::*;

pub mod constants {
    pub const ENTITY_DATA_KEY_DISPLAY_FIREWORK: i32 = ENTITY_DATA_KEY_DISPLAY_BLOCK_STATE;
    pub const ENTITY_DATA_KEY_HORSE_FLAGS: i32 = ENTITY_DATA_KEY_DISPLAY_BLOCK_STATE;
    pub const ENTITY_DATA_KEY_WITHER_SKULL_DANGEROUS: i32 = ENTITY_DATA_KEY_DISPLAY_BLOCK_STATE;
    pub const ENTITY_DATA_KEY_UNKNOWN_HORSE_INTEGER25: i32 = ENTITY_DATA_KEY_USING_ITEM;

    pub const ENTITY_DATA_KEY_FLAGS: i32 = 0;
    pub const ENTITY_DATA_KEY_STRUCTURAL_INTEGRITY: i32 = 1;
    pub const ENTITY_DATA_KEY_VARIANT: i32 = 2;
    pub const ENTITY_DATA_KEY_COLOR_INDEX: i32 = 3;
    pub const ENTITY_DATA_KEY_NAME: i32 = 4;
    pub const ENTITY_DATA_KEY_OWNER: i32 = 5;
    pub const ENTITY_DATA_KEY_TARGET: i32 = 6;
    pub const ENTITY_DATA_KEY_AIR_SUPPLY: i32 = 7;
    pub const ENTITY_DATA_KEY_EFFECT_COLOR: i32 = 8;
    pub const ENTITY_DATA_KEY_EFFECT_AMBIENCE: i32 = 9;
    pub const ENTITY_DATA_KEY_JUMP_DURATION: i32 = 10;
    pub const ENTITY_DATA_KEY_HURT: i32 = 11;
    pub const ENTITY_DATA_KEY_HURT_DIRECTION: i32 = 12;
    pub const ENTITY_DATA_KEY_ROW_TIME_LEFT: i32 = 13;
    pub const ENTITY_DATA_KEY_ROW_TIME_RIGHT: i32 = 14;
    pub const ENTITY_DATA_KEY_VALUE: i32 = 15;
    pub const ENTITY_DATA_KEY_DISPLAY_BLOCK_STATE: i32 = 16;
    pub const ENTITY_DATA_KEY_DISPLAY_OFFSET: i32 = 17;
    pub const ENTITY_DATA_KEY_CUSTOM_DISPLAY: i32 = 18;
    pub const ENTITY_DATA_KEY_SWELL: i32 = 19;
    pub const ENTITY_DATA_KEY_OLD_SWELL: i32 = 20;
    pub const ENTITY_DATA_KEY_SWELL_DIRECTION: i32 = 21;
    pub const ENTITY_DATA_KEY_CHARGE_AMOUNT: i32 = 22;
    pub const ENTITY_DATA_KEY_CARRY_BLOCK_RUNTIME_ID: i32 = 23;
    pub const ENTITY_DATA_KEY_CLIENT_EVENT: i32 = 24;
    pub const ENTITY_DATA_KEY_USING_ITEM: i32 = 25;
    pub const ENTITY_DATA_KEY_PLAYER_FLAGS: i32 = 26;
    pub const ENTITY_DATA_KEY_PLAYER_INDEX: i32 = 27;
    pub const ENTITY_DATA_KEY_BED_POSITION: i32 = 28;
    pub const ENTITY_DATA_KEY_POWER_X: i32 = 29;
    pub const ENTITY_DATA_KEY_POWER_Y: i32 = 30;
    pub const ENTITY_DATA_KEY_POWER_Z: i32 = 31;
    pub const ENTITY_DATA_KEY_AUX_POWER: i32 = 32;
    pub const ENTITY_DATA_KEY_FISH_X: i32 = 33;
    pub const ENTITY_DATA_KEY_FISH_Z: i32 = 34;
    pub const ENTITY_DATA_KEY_FISH_ANGLE: i32 = 35;
    pub const ENTITY_DATA_KEY_AUX_VALUE_DATA: i32 = 36;
    pub const ENTITY_DATA_KEY_LEASH_HOLDER: i32 = 37;
    pub const ENTITY_DATA_KEY_SCALE: i32 = 38;
    pub const ENTITY_DATA_KEY_HAS_NPC: i32 = 39;
    pub const ENTITY_DATA_KEY_NPC_DATA: i32 = 40;
    pub const ENTITY_DATA_KEY_ACTIONS: i32 = 41;
    pub const ENTITY_DATA_KEY_AIR_SUPPLY_MAX: i32 = 42;
    pub const ENTITY_DATA_KEY_MARK_VARIANT: i32 = 43;
    pub const ENTITY_DATA_KEY_CONTAINER_TYPE: i32 = 44;
    pub const ENTITY_DATA_KEY_CONTAINER_SIZE: i32 = 45;
    pub const ENTITY_DATA_KEY_CONTAINER_STRENGTH_MODIFIER: i32 = 46;
    pub const ENTITY_DATA_KEY_BLOCK_TARGET: i32 = 47;
    pub const ENTITY_DATA_KEY_INVULNERABLE_TICKS: i32 = 48;
    pub const ENTITY_DATA_KEY_TARGET_A: i32 = 49;
    pub const ENTITY_DATA_KEY_TARGET_B: i32 = 50;
    pub const ENTITY_DATA_KEY_TARGET_C: i32 = 51;
    pub const ENTITY_DATA_KEY_AERIAL_ATTACK: i32 = 52;
    pub const ENTITY_DATA_KEY_WIDTH: i32 = 53;
    pub const ENTITY_DATA_KEY_HEIGHT: i32 = 54;
    pub const ENTITY_DATA_KEY_FUSE_TIME: i32 = 55;
    pub const ENTITY_DATA_KEY_SEAT_OFFSET: i32 = 56;
    pub const ENTITY_DATA_KEY_SEAT_LOCK_PASSENGER_ROTATION: i32 = 57;
    pub const ENTITY_DATA_KEY_SEAT_LOCK_PASSENGER_ROTATION_DEGREES: i32 = 58;
    pub const ENTITY_DATA_KEY_SEAT_ROTATION_OFFSET: i32 = 59;
    pub const ENTITY_DATA_KEY_SEAT_ROTATION_OFFSET_DEGREES: i32 = 60;
    pub const ENTITY_DATA_KEY_DATA_RADIUS: i32 = 61;
    pub const ENTITY_DATA_KEY_DATA_WAITING: i32 = 62;
    pub const ENTITY_DATA_KEY_DATA_PARTICLE: i32 = 63;
    pub const ENTITY_DATA_KEY_PEEK_ID: i32 = 64;
    pub const ENTITY_DATA_KEY_ATTACH_FACE: i32 = 65;
    pub const ENTITY_DATA_KEY_ATTACHED: i32 = 66;
    pub const ENTITY_DATA_KEY_ATTACHED_POSITION: i32 = 67;
    pub const ENTITY_DATA_KEY_TRADE_TARGET: i32 = 68;
    pub const ENTITY_DATA_KEY_CAREER: i32 = 69;
    pub const ENTITY_DATA_KEY_HAS_COMMAND_BLOCK: i32 = 70;
    pub const ENTITY_DATA_KEY_COMMAND_NAME: i32 = 71;
    pub const ENTITY_DATA_KEY_LAST_COMMAND_OUTPUT: i32 = 72;
    pub const ENTITY_DATA_KEY_TRACK_COMMAND_OUTPUT: i32 = 73;
    pub const ENTITY_DATA_KEY_CONTROLLING_SEAT_INDEX: i32 = 74;
    pub const ENTITY_DATA_KEY_STRENGTH: i32 = 75;
    pub const ENTITY_DATA_KEY_STRENGTH_MAX: i32 = 76;
    pub const ENTITY_DATA_KEY_DATA_SPELL_CASTING_COLOR: i32 = 77;
    pub const ENTITY_DATA_KEY_DATA_LIFETIME_TICKS: i32 = 78;
    pub const ENTITY_DATA_KEY_POSE_INDEX: i32 = 79;
    pub const ENTITY_DATA_KEY_DATA_TICK_OFFSET: i32 = 80;
    pub const ENTITY_DATA_KEY_ALWAYS_SHOW_NAME_TAG: i32 = 81;
    pub const ENTITY_DATA_KEY_COLOR_TWO_INDEX: i32 = 82;
    pub const ENTITY_DATA_KEY_NAME_AUTHOR: i32 = 83;
    pub const ENTITY_DATA_KEY_SCORE: i32 = 84;
    pub const ENTITY_DATA_KEY_BALLOON_ANCHOR: i32 = 85;
    pub const ENTITY_DATA_KEY_PUFFED_STATE: i32 = 86;
    pub const ENTITY_DATA_KEY_BUBBLE_TIME: i32 = 87;
    pub const ENTITY_DATA_KEY_AGENT: i32 = 88;
    pub const ENTITY_DATA_KEY_SITTING_AMOUNT: i32 = 89;
    pub const ENTITY_DATA_KEY_SITTING_AMOUNT_PREVIOUS: i32 = 90;
    pub const ENTITY_DATA_KEY_EATING_COUNTER: i32 = 91;
    pub const ENTITY_DATA_KEY_FLAGS_TWO: i32 = 92;
    pub const ENTITY_DATA_KEY_LAYING_AMOUNT: i32 = 93;
    pub const ENTITY_DATA_KEY_LAYING_AMOUNT_PREVIOUS: i32 = 94;
    pub const ENTITY_DATA_KEY_DATA_DURATION: i32 = 95;
    pub const ENTITY_DATA_KEY_DATA_SPAWN_TIME: i32 = 96;
    pub const ENTITY_DATA_KEY_DATA_CHANGE_RATE: i32 = 97;
    pub const ENTITY_DATA_KEY_DATA_CHANGE_ON_PICKUP: i32 = 98;
    pub const ENTITY_DATA_KEY_DATA_PICKUP_COUNT: i32 = 99;
    pub const ENTITY_DATA_KEY_INTERACT_TEXT: i32 = 100;
    pub const ENTITY_DATA_KEY_TRADE_TIER: i32 = 101;
    pub const ENTITY_DATA_KEY_MAX_TRADE_TIER: i32 = 102;
    pub const ENTITY_DATA_KEY_TRADE_EXPERIENCE: i32 = 103;
    pub const ENTITY_DATA_KEY_SKIN_ID: i32 = 104;
    pub const ENTITY_DATA_KEY_SPAWNING_FRAMES: i32 = 105;
    pub const ENTITY_DATA_KEY_COMMAND_BLOCK_TICK_DELAY: i32 = 106;
    pub const ENTITY_DATA_KEY_COMMAND_BLOCK_EXECUTE_ON_FIRST_TICK: i32 = 107;
    pub const ENTITY_DATA_KEY_AMBIENT_SOUND_INTERVAL: i32 = 108;
    pub const ENTITY_DATA_KEY_AMBIENT_SOUND_INTERVAL_RANGE: i32 = 109;
    pub const ENTITY_DATA_KEY_AMBIENT_SOUND_EVENT_NAME: i32 = 110;
    pub const ENTITY_DATA_KEY_FALL_DAMAGE_MULTIPLIER: i32 = 111;
    pub const ENTITY_DATA_KEY_NAME_RAW_TEXT: i32 = 112;
    pub const ENTITY_DATA_KEY_CAN_RIDE_TARGET: i32 = 113;
    pub const ENTITY_DATA_KEY_LOW_TIER_CURED_TRADE_DISCOUNT: i32 = 114;
    pub const ENTITY_DATA_KEY_HIGH_TIER_CURED_TRADE_DISCOUNT: i32 = 115;
    pub const ENTITY_DATA_KEY_NEARBY_CURED_TRADE_DISCOUNT: i32 = 116;
    pub const ENTITY_DATA_KEY_NEARBY_CURED_DISCOUNT_TIME_STAMP: i32 = 117;
    pub const ENTITY_DATA_KEY_HIT_BOX: i32 = 118;
    pub const ENTITY_DATA_KEY_IS_BUOYANT: i32 = 119;
    pub const ENTITY_DATA_KEY_FREEZING_EFFECT_STRENGTH: i32 = 120;
    pub const ENTITY_DATA_KEY_BUOYANCY_DATA: i32 = 121;
    pub const ENTITY_DATA_KEY_GOAT_HORN_COUNT: i32 = 122;
    pub const ENTITY_DATA_KEY_BASE_RUNTIME_ID: i32 = 123;
    pub const ENTITY_DATA_KEY_MOVEMENT_SOUND_DISTANCE_OFFSET: i32 = 124;
    pub const ENTITY_DATA_KEY_HEARTBEAT_INTERVAL_TICKS: i32 = 125;
    pub const ENTITY_DATA_KEY_HEARTBEAT_SOUND_EVENT: i32 = 126;
    pub const ENTITY_DATA_KEY_PLAYER_LAST_DEATH_POSITION: i32 = 127;
    pub const ENTITY_DATA_KEY_PLAYER_LAST_DEATH_DIMENSION: i32 = 128;
    pub const ENTITY_DATA_KEY_PLAYER_HAS_DIED: i32 = 129;
    pub const ENTITY_DATA_KEY_COLLISION_BOX: i32 = 130;
    pub const ENTITY_DATA_KEY_VISIBLE_MOB_EFFECTS: i32 = 131;
    pub const ENTITY_DATA_KEY_FILTERED_NAME: i32 = 132;
    pub const ENTITY_DATA_KEY_ENTER_BED_POSITION: i32 = 133;
    pub const ENTITY_DATA_KEY_SEAT_THIRD_PERSON_CAMERA_RADIUS: i32 = 134;
    pub const ENTITY_DATA_KEY_SEAT_CAMERA_RELAX_DISTANCE_SMOOTHING: i32 = 135;
    pub const ENTITY_DATA_KEY_AIM_ASSIST_PRIORITY_PRESET_ID: i32 = 136;
    pub const ENTITY_DATA_KEY_AIM_ASSIST_PRIORITY_CATEGORY_ID: i32 = 137;
    pub const ENTITY_DATA_KEY_AIM_ASSIST_PRIORITY_ACTOR_ID: i32 = 138;
    pub const ENTITY_DATA_KEY_ARROW_SHOOTER_ID: i32 = 139;
    pub const ENTITY_DATA_KEY_FIREWORK_DIRECTION: i32 = 140;
    pub const ENTITY_DATA_KEY_FIREWORK_SHOOTER_ID: i32 = 141;
    pub const ENTITY_DATA_KEY_RESERVED139: i32 = 142;
    pub const ENTITY_DATA_KEY_NAMEPLATE_RENDER_DISTANCE_MAX: i32 = 143;
    pub const ENTITY_DATA_FLAG_ON_FIRE: i32 = 0;
    pub const ENTITY_DATA_FLAG_SNEAKING: i32 = 1;
    pub const ENTITY_DATA_FLAG_RIDING: i32 = 2;
    pub const ENTITY_DATA_FLAG_SPRINTING: i32 = 3;
    pub const ENTITY_DATA_FLAG_USING_ITEM: i32 = 4;
    pub const ENTITY_DATA_FLAG_INVISIBLE: i32 = 5;
    pub const ENTITY_DATA_FLAG_TEMPTED: i32 = 6;
    pub const ENTITY_DATA_FLAG_IN_LOVE: i32 = 7;
    pub const ENTITY_DATA_FLAG_SADDLED: i32 = 8;
    pub const ENTITY_DATA_FLAG_POWERED: i32 = 9;
    pub const ENTITY_DATA_FLAG_IGNITED: i32 = 10;
    pub const ENTITY_DATA_FLAG_BABY: i32 = 11;
    pub const ENTITY_DATA_FLAG_CONVERTING: i32 = 12;
    pub const ENTITY_DATA_FLAG_CRITICAL: i32 = 13;
    pub const ENTITY_DATA_FLAG_SHOW_NAME: i32 = 14;
    pub const ENTITY_DATA_FLAG_ALWAYS_SHOW_NAME: i32 = 15;
    pub const ENTITY_DATA_FLAG_NO_AI: i32 = 16;
    pub const ENTITY_DATA_FLAG_SILENT: i32 = 17;
    pub const ENTITY_DATA_FLAG_WALL_CLIMBING: i32 = 18;
    pub const ENTITY_DATA_FLAG_CLIMB: i32 = 19;
    pub const ENTITY_DATA_FLAG_SWIM: i32 = 20;
    pub const ENTITY_DATA_FLAG_FLY: i32 = 21;
    pub const ENTITY_DATA_FLAG_WALK: i32 = 22;
    pub const ENTITY_DATA_FLAG_RESTING: i32 = 23;
    pub const ENTITY_DATA_FLAG_SITTING: i32 = 24;
    pub const ENTITY_DATA_FLAG_ANGRY: i32 = 25;
    pub const ENTITY_DATA_FLAG_INTERESTED: i32 = 26;
    pub const ENTITY_DATA_FLAG_CHARGED: i32 = 27;
    pub const ENTITY_DATA_FLAG_TAMED: i32 = 28;
    pub const ENTITY_DATA_FLAG_ORPHANED: i32 = 29;
    pub const ENTITY_DATA_FLAG_LEASHED: i32 = 30;
    pub const ENTITY_DATA_FLAG_SHEARED: i32 = 31;
    pub const ENTITY_DATA_FLAG_GLIDING: i32 = 32;
    pub const ENTITY_DATA_FLAG_ELDER: i32 = 33;
    pub const ENTITY_DATA_FLAG_MOVING: i32 = 34;
    pub const ENTITY_DATA_FLAG_BREATHING: i32 = 35;
    pub const ENTITY_DATA_FLAG_CHESTED: i32 = 36;
    pub const ENTITY_DATA_FLAG_STACKABLE: i32 = 37;
    pub const ENTITY_DATA_FLAG_SHOW_BOTTOM: i32 = 38;
    pub const ENTITY_DATA_FLAG_STANDING: i32 = 39;
    pub const ENTITY_DATA_FLAG_SHAKING: i32 = 40;
    pub const ENTITY_DATA_FLAG_IDLING: i32 = 41;
    pub const ENTITY_DATA_FLAG_CASTING: i32 = 42;
    pub const ENTITY_DATA_FLAG_CHARGING: i32 = 43;
    pub const ENTITY_DATA_FLAG_KEYBOARD_CONTROLLED: i32 = 44;
    pub const ENTITY_DATA_FLAG_POWER_JUMP: i32 = 45;
    pub const ENTITY_DATA_FLAG_DASH: i32 = 46;
    pub const ENTITY_DATA_FLAG_LINGERING: i32 = 47;
    pub const ENTITY_DATA_FLAG_HAS_COLLISION: i32 = 48;
    pub const ENTITY_DATA_FLAG_HAS_GRAVITY: i32 = 49;
    pub const ENTITY_DATA_FLAG_FIRE_IMMUNE: i32 = 50;
    pub const ENTITY_DATA_FLAG_DANCING: i32 = 51;
    pub const ENTITY_DATA_FLAG_ENCHANTED: i32 = 52;
    pub const ENTITY_DATA_FLAG_RETURN_TRIDENT: i32 = 53;
    pub const ENTITY_DATA_FLAG_CONTAINER_PRIVATE: i32 = 54;
    pub const ENTITY_DATA_FLAG_TRANSFORMING: i32 = 55;
    pub const ENTITY_DATA_FLAG_DAMAGE_NEARBY_MOBS: i32 = 56;
    pub const ENTITY_DATA_FLAG_SWIMMING: i32 = 57;
    pub const ENTITY_DATA_FLAG_BRIBED: i32 = 58;
    pub const ENTITY_DATA_FLAG_PREGNANT: i32 = 59;
    pub const ENTITY_DATA_FLAG_LAYING_EGG: i32 = 60;
    pub const ENTITY_DATA_FLAG_PASSENGER_CAN_PICK: i32 = 61;
    pub const ENTITY_DATA_FLAG_TRANSITION_SITTING: i32 = 62;
    pub const ENTITY_DATA_FLAG_EATING: i32 = 63;
    pub const ENTITY_DATA_FLAG_LAYING_DOWN: i32 = 64;
    pub const ENTITY_DATA_FLAG_SNEEZING: i32 = 65;
    pub const ENTITY_DATA_FLAG_TRUSTING: i32 = 66;
    pub const ENTITY_DATA_FLAG_ROLLING: i32 = 67;
    pub const ENTITY_DATA_FLAG_SCARED: i32 = 68;
    pub const ENTITY_DATA_FLAG_IN_SCAFFOLDING: i32 = 69;
    pub const ENTITY_DATA_FLAG_OVER_SCAFFOLDING: i32 = 70;
    pub const ENTITY_DATA_FLAG_DESCEND_THROUGH_BLOCK: i32 = 71;
    pub const ENTITY_DATA_FLAG_BLOCKING: i32 = 72;
    pub const ENTITY_DATA_FLAG_TRANSITION_BLOCKING: i32 = 73;
    pub const ENTITY_DATA_FLAG_BLOCKED_USING_SHIELD: i32 = 74;
    pub const ENTITY_DATA_FLAG_BLOCKED_USING_DAMAGED_SHIELD: i32 = 75;
    pub const ENTITY_DATA_FLAG_SLEEPING: i32 = 76;
    pub const ENTITY_DATA_FLAG_WANTS_TO_WAKE: i32 = 77;
    pub const ENTITY_DATA_FLAG_TRADE_INTEREST: i32 = 78;
    pub const ENTITY_DATA_FLAG_DOOR_BREAKER: i32 = 79;
    pub const ENTITY_DATA_FLAG_BREAKING_OBSTRUCTION: i32 = 80;
    pub const ENTITY_DATA_FLAG_DOOR_OPENER: i32 = 81;
    pub const ENTITY_DATA_FLAG_CAPTAIN: i32 = 82;
    pub const ENTITY_DATA_FLAG_STUNNED: i32 = 83;
    pub const ENTITY_DATA_FLAG_ROARING: i32 = 84;
    pub const ENTITY_DATA_FLAG_DELAYED_ATTACK: i32 = 85;
    pub const ENTITY_DATA_FLAG_AVOIDING_MOBS: i32 = 86;
    pub const ENTITY_DATA_FLAG_AVOIDING_BLOCK: i32 = 87;
    pub const ENTITY_DATA_FLAG_FACING_TARGET_TO_RANGE_ATTACK: i32 = 88;
    pub const ENTITY_DATA_FLAG_HIDDEN_WHEN_INVISIBLE: i32 = 89;
    pub const ENTITY_DATA_FLAG_IN_UI: i32 = 90;
    pub const ENTITY_DATA_FLAG_STALKING: i32 = 91;
    pub const ENTITY_DATA_FLAG_EMOTING: i32 = 92;
    pub const ENTITY_DATA_FLAG_CELEBRATING: i32 = 93;
    pub const ENTITY_DATA_FLAG_ADMIRING: i32 = 94;
    pub const ENTITY_DATA_FLAG_CELEBRATING_SPECIAL: i32 = 95;
    pub const ENTITY_DATA_FLAG_OUT_OF_CONTROL: i32 = 96;
    pub const ENTITY_DATA_FLAG_RAM_ATTACK: i32 = 97;
    pub const ENTITY_DATA_FLAG_PLAYING_DEAD: i32 = 98;
    pub const ENTITY_DATA_FLAG_IN_ASCENDING_BLOCK: i32 = 99;
    pub const ENTITY_DATA_FLAG_OVER_DESCENDING_BLOCK: i32 = 100;
    pub const ENTITY_DATA_FLAG_CROAKING: i32 = 101;
    pub const ENTITY_DATA_FLAG_DIGEST_MOB: i32 = 102;
    pub const ENTITY_DATA_FLAG_JUMP_GOAL: i32 = 103;
    pub const ENTITY_DATA_FLAG_EMERGING: i32 = 104;
    pub const ENTITY_DATA_FLAG_SNIFFING: i32 = 105;
    pub const ENTITY_DATA_FLAG_DIGGING: i32 = 106;
    pub const ENTITY_DATA_FLAG_SONIC_BOOM: i32 = 107;
    pub const ENTITY_DATA_FLAG_HAS_DASH_TIMEOUT: i32 = 108;
    pub const ENTITY_DATA_FLAG_PUSH_TOWARDS_CLOSEST_SPACE: i32 = 109;
    pub const ENTITY_DATA_FLAG_SCENTING: i32 = 110;
    pub const ENTITY_DATA_FLAG_RISING: i32 = 111;
    pub const ENTITY_DATA_FLAG_FEELING_HAPPY: i32 = 112;
    pub const ENTITY_DATA_FLAG_SEARCHING: i32 = 113;
    pub const ENTITY_DATA_FLAG_CRAWLING: i32 = 114;
    pub const ENTITY_DATA_FLAG_TIMER_FLAG1: i32 = 115;
    pub const ENTITY_DATA_FLAG_TIMER_FLAG2: i32 = 116;
    pub const ENTITY_DATA_FLAG_TIMER_FLAG3: i32 = 117;
    pub const ENTITY_DATA_FLAG_BODY_ROTATION_BLOCKED: i32 = 118;
    pub const ENTITY_DATA_FLAG_RENDER_WHEN_INVISIBLE: i32 = 119;
    pub const ENTITY_DATA_FLAG_BODY_ROTATION_AXIS_ALIGNED: i32 = 120;
    pub const ENTITY_DATA_FLAG_COLLIDABLE: i32 = 121;
    pub const ENTITY_DATA_FLAG_WASD_AIR_CONTROLLED: i32 = 122;
    pub const ENTITY_DATA_FLAG_DOES_SERVER_AUTH_ONLY_DISMOUNT: i32 = 123;
    pub const ENTITY_DATA_FLAG_BODY_ROTATION_ALWAYS_FOLLOWS_HEAD: i32 = 124;
    pub const ENTITY_DATA_FLAG_CAN_USE_VERTICAL_MOVEMENT_ACTION: i32 = 125;
    pub const ENTITY_DATA_FLAG_ROTATION_LOCKED_TO_VEHICLE: i32 = 126;
    pub const ENTITY_DATA_FLAG_USES_LEGACY_FRICTION: i32 = 127;
    pub const ENTITY_DATA_FLAG_USES_UNIFORM_AIR_DRAG: i32 = 128;
    pub const ENTITY_DATA_FLAG_NAMEPLATE_DEPTH_TESTED: i32 = 129;
    pub const ENTITY_DATA_FLAG_NOT_PICKABLE_FROM_INSIDE: i32 = 130;
    pub const ENTITY_DATA_FLAG_COUNT: i32 = 133;
    pub const ENTITY_DATA_TYPE_BYTE: i32 = 0;
    pub const ENTITY_DATA_TYPE_INT16: i32 = 1;
    pub const ENTITY_DATA_TYPE_INT32: i32 = 2;
    pub const ENTITY_DATA_TYPE_FLOAT32: i32 = 3;
    pub const ENTITY_DATA_TYPE_STRING: i32 = 4;
    pub const ENTITY_DATA_TYPE_COMPOUND_TAG: i32 = 5;
    pub const ENTITY_DATA_TYPE_BLOCK_POS: i32 = 6;
    pub const ENTITY_DATA_TYPE_INT64: i32 = 7;
    pub const ENTITY_DATA_TYPE_VEC3: i32 = 8;
}

#[derive(Clone, Debug, PartialEq)]
pub enum Metadata {
    Byte(u8),
    Short(i16),
    Int(i32),
    Float(f32),
    String(String),
    Compound(Compound),
    BlockPos(BlockPos),
    Long(i64),
    Vec3(Vec3),
}
impl Default for Metadata {
    fn default() -> Self {
        Self::Byte(0)
    }
}

impl Wire for Metadata {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = match self {
            Self::Byte(_) => 0,
            Self::Short(_) => 1,
            Self::Int(_) => 2,
            Self::Float(_) => 3,
            Self::String(_) => 4,
            Self::Compound(_) => 5,
            Self::BlockPos(_) => 6,
            Self::Long(_) => 7,
            Self::Vec3(_) => 8,
        };
        io.var_u32(&mut k)?;
        io.u8(&mut (k as u8))?;
        if io.reading() {
            *self = match k {
                0 => Self::Byte(0),
                1 => Self::Short(0),
                2 => Self::Int(0),
                3 => Self::Float(0.),
                4 => Self::String(String::new()),
                5 => Self::Compound(Compound::new()),
                6 => Self::BlockPos([0; 3]),
                7 => Self::Long(0),
                8 => Self::Vec3([0.; 3]),
                _ => bail!("unknown metadata type"),
            };
        }
        match self {
            Self::Byte(v) => io.u8(v),
            Self::Short(v) => io.i16(v),
            Self::Int(v) => io.var_i32(v),
            Self::Float(v) => io.f32(v),
            Self::String(v) => io.string(v),
            Self::Compound(v) => io.nbt(v),
            Self::BlockPos(v) => io.block_pos(v),
            Self::Long(v) => io.var_i64(v),
            Self::Vec3(v) => io.vec3(v),
        }
    }
}

impl Wire for EntityMetadata {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut n = self.len().try_into()?;
        io.var_u32(&mut n)?;
        ensure!(n as usize <= io.slice_limit, "metadata limit");
        if io.reading() {
            self.clear();
            for _ in 0..n {
                let mut key = 0;
                io.var_u32(&mut key)?;
                let mut v = Metadata::default();
                v.marshal(io)?;
                self.insert(key, v);
            }
        } else {
            for (&mut_key, v) in self {
                let mut key = mut_key;
                io.var_u32(&mut key)?;
                v.marshal(io)?;
            }
        }
        Ok(())
    }
}
