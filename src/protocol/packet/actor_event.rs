use crate::protocol::*;

pub mod constants {
    pub const ACTOR_EVENT_JUMP: i32 = 1;
    pub const ACTOR_EVENT_HURT: i32 = 2;
    pub const ACTOR_EVENT_DEATH: i32 = 3;
    pub const ACTOR_EVENT_START_ATTACKING: i32 = 4;
    pub const ACTOR_EVENT_STOP_ATTACKING: i32 = 5;
    pub const ACTOR_EVENT_TAMING_FAILED: i32 = 6;
    pub const ACTOR_EVENT_TAMING_SUCCEEDED: i32 = 7;
    pub const ACTOR_EVENT_SHAKE_WETNESS: i32 = 8;
    pub const ACTOR_EVENT_USE_ITEM: i32 = 9;
    pub const ACTOR_EVENT_EAT_GRASS: i32 = 10;
    pub const ACTOR_EVENT_FISHHOOK_BUBBLE: i32 = 11;
    pub const ACTOR_EVENT_FISHHOOK_FISH_POSITION: i32 = 12;
    pub const ACTOR_EVENT_FISHHOOK_HOOK_TIME: i32 = 13;
    pub const ACTOR_EVENT_FISHHOOK_TEASE: i32 = 14;
    pub const ACTOR_EVENT_SQUID_FLEEING: i32 = 15;
    pub const ACTOR_EVENT_ZOMBIE_CONVERTING: i32 = 16;
    pub const ACTOR_EVENT_PLAY_AMBIENT: i32 = 17;
    pub const ACTOR_EVENT_SPAWN_ALIVE: i32 = 18;
    pub const ACTOR_EVENT_START_OFFER_FLOWER: i32 = 19;
    pub const ACTOR_EVENT_STOP_OFFER_FLOWER: i32 = 20;
    pub const ACTOR_EVENT_LOVE_HEARTS: i32 = 21;
    pub const ACTOR_EVENT_VILLAGER_ANGRY: i32 = 22;
    pub const ACTOR_EVENT_VILLAGER_HAPPY: i32 = 23;
    pub const ACTOR_EVENT_WITCH_HAT_MAGIC: i32 = 24;
    pub const ACTOR_EVENT_FIREWORKS_EXPLODE: i32 = 25;
    pub const ACTOR_EVENT_IN_LOVE_HEARTS: i32 = 26;
    pub const ACTOR_EVENT_SILVERFISH_MERGE_ANIMATION: i32 = 27;
    pub const ACTOR_EVENT_GUARDIAN_ATTACK_SOUND: i32 = 28;
    pub const ACTOR_EVENT_DRINK_POTION: i32 = 29;
    pub const ACTOR_EVENT_THROW_POTION: i32 = 30;
    pub const ACTOR_EVENT_CART_WITH_PRIME_TNT: i32 = 31;
    pub const ACTOR_EVENT_PRIME_CREEPER: i32 = 32;
    pub const ACTOR_EVENT_AIR_SUPPLY: i32 = 33;
    pub const ACTOR_EVENT_ADD_PLAYER_LEVELS: i32 = 34;
    pub const ACTOR_EVENT_GUARDIAN_MINING_FATIGUE: i32 = 35;
    pub const ACTOR_EVENT_AGENT_SWING_ARM: i32 = 36;
    pub const ACTOR_EVENT_DRAGON_START_DEATH_ANIM: i32 = 37;
    pub const ACTOR_EVENT_GROUND_DUST: i32 = 38;
    pub const ACTOR_EVENT_SHAKE: i32 = 39;
    pub const ACTOR_EVENT_FEED: i32 = 57;
    pub const ACTOR_EVENT_BABY_EAT: i32 = 60;
    pub const ACTOR_EVENT_INSTANT_DEATH: i32 = 61;
    pub const ACTOR_EVENT_NOTIFY_TRADE: i32 = 62;
    pub const ACTOR_EVENT_LEASH_DESTROYED: i32 = 63;
    pub const ACTOR_EVENT_CARAVAN_UPDATED: i32 = 64;
    pub const ACTOR_EVENT_TALISMAN_ACTIVATE: i32 = 65;
    pub const ACTOR_EVENT_UPDATE_STRUCTURE_FEATURE: i32 = 66;
    pub const ACTOR_EVENT_PLAYER_SPAWNED_MOB: i32 = 67;
    pub const ACTOR_EVENT_PUKE: i32 = 68;
    pub const ACTOR_EVENT_UPDATE_STACK_SIZE: i32 = 69;
    pub const ACTOR_EVENT_START_SWIMMING: i32 = 70;
    pub const ACTOR_EVENT_BALLOON_POP: i32 = 71;
    pub const ACTOR_EVENT_TREASURE_HUNT: i32 = 72;
    pub const ACTOR_EVENT_SUMMON_AGENT: i32 = 73;
    pub const ACTOR_EVENT_FINISHED_CHARGING_ITEM: i32 = 74;
    pub const ACTOR_EVENT_LANDED_ON_GROUND: i32 = 75;
    pub const ACTOR_EVENT_ACTOR_GROW_UP: i32 = 76;
    pub const ACTOR_EVENT_VIBRATION_DETECTED: i32 = 77;
    pub const ACTOR_EVENT_DRINK_MILK: i32 = 78;
    pub const ACTOR_EVENT_WETNESS_STOP: i32 = 79;
    pub const ACTOR_EVENT_KINETIC_DAMAGE_DEALT: i32 = 80;
    pub const ACTOR_EVENT_HURT_WITHOUT_RECEIVING_DAMAGE: i32 = 81;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActorEvent {
    pub entity_runtime_id: u64,
    pub event_type: u8,
    pub event_data: i32,
    pub fire_at_position: Option<Vec3>,
}

impl Packet for ActorEvent {
    const ID: u32 = 27;
}

impl Wire for ActorEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.event_type)?;
        io.var_i32(&mut self.event_data)?;
        io.optional(&mut self.fire_at_position, |v, io| io.vec3(v))?;
        Ok(())
    }
}
