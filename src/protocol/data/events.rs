use crate::protocol::*;

pub mod constants {
    pub const WAX_NOT_OXIDISED: u16 = 0xa609;
    pub const WAX_EXPOSED: u16 = 0xa809;
    pub const WAX_WEATHERED: u16 = 0xaa09;
    pub const WAX_OXIDISED: u16 = 0xac09;
    pub const UN_WAX_NOT_OXIDISED: u16 = 0xae09;
    pub const UN_WAX_EXPOSED: u16 = 0xb009;
    pub const UN_WAX_WEATHERED: u16 = 0xb209;
    pub const UN_WAX_OXIDISED: u16 = 0xfa0a;

    pub const EVENT_TYPE_ACHIEVEMENT_AWARDED: i32 = 0;
    pub const EVENT_TYPE_ENTITY_INTERACT: i32 = 1;
    pub const EVENT_TYPE_PORTAL_BUILT: i32 = 2;
    pub const EVENT_TYPE_PORTAL_USED: i32 = 3;
    pub const EVENT_TYPE_MOB_KILLED: i32 = 4;
    pub const EVENT_TYPE_CAULDRON_USED: i32 = 5;
    pub const EVENT_TYPE_PLAYER_DIED: i32 = 6;
    pub const EVENT_TYPE_BOSS_KILLED: i32 = 7;
    pub const EVENT_TYPE_AGENT_COMMAND: i32 = 8;
    pub const EVENT_TYPE_AGENT_CREATED: i32 = 9;
    pub const EVENT_TYPE_PATTERN_REMOVED: i32 = 10;
    pub const EVENT_TYPE_SLASH_COMMAND_EXECUTED: i32 = 11;
    pub const EVENT_TYPE_FISH_BUCKETED: i32 = 12;
    pub const EVENT_TYPE_MOB_BORN: i32 = 13;
    pub const EVENT_TYPE_PET_DIED: i32 = 14;
    pub const EVENT_TYPE_CAULDRON_INTERACT: i32 = 15;
    pub const EVENT_TYPE_COMPOSTER_INTERACT: i32 = 16;
    pub const EVENT_TYPE_BELL_USED: i32 = 17;
    pub const EVENT_TYPE_ENTITY_DEFINITION_TRIGGER: i32 = 18;
    pub const EVENT_TYPE_RAID_UPDATE: i32 = 19;
    pub const EVENT_TYPE_MOVEMENT_ANOMALY: i32 = 20;
    pub const EVENT_TYPE_MOVEMENT_CORRECTED: i32 = 21;
    pub const EVENT_TYPE_EXTRACT_HONEY: i32 = 22;
    pub const EVENT_TYPE_TARGET_BLOCK_HIT: i32 = 23;
    pub const EVENT_TYPE_PIGLIN_BARTER: i32 = 24;
    pub const EVENT_TYPE_PLAYER_WAXED_OR_UNWAXED_COPPER: i32 = 25;
    pub const EVENT_TYPE_CODE_BUILDER_RUNTIME_ACTION: i32 = 26;
    pub const EVENT_TYPE_CODE_BUILDER_SCOREBOARD: i32 = 27;
    pub const EVENT_TYPE_STRIDER_RIDDEN_IN_LAVA_IN_OVERWORLD: i32 = 28;
    pub const EVENT_TYPE_SNEAK_CLOSE_TO_SCULK_SENSOR: i32 = 29;
    pub const EVENT_TYPE_CAREFUL_RESTORATION: i32 = 30;
    pub const EVENT_TYPE_ITEM_USED: i32 = 31;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AchievementAwardedEvent {
    pub achievement_id: u8,
}

impl Wire for AchievementAwardedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.achievement_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityInteractEvent {
    pub interacted_entity_id: i64,
    pub interaction_type: u8,
    pub interaction_entity_type: i32,
    pub entity_variant: i32,
    pub entity_colour: u8,
}

impl Wire for EntityInteractEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.interacted_entity_id)?;
        io.u8(&mut self.interaction_type)?;
        io.var_i32(&mut self.interaction_entity_type)?;
        io.var_i32(&mut self.entity_variant)?;
        io.u8(&mut self.entity_colour)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortalBuiltEvent {
    pub dimension_id: i32,
}

impl Wire for PortalBuiltEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.dimension_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortalUsedEvent {
    pub from_dimension_id: i32,
    pub to_dimension_id: i32,
}

impl Wire for PortalUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.from_dimension_id)?;
        io.var_i32(&mut self.to_dimension_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobKilledEvent {
    pub killer_entity_unique_id: i64,
    pub victim_entity_unique_id: i64,
    pub killer_entity_type: i32,
    pub entity_damage_cause: i32,
    pub villager_trade_tier: i32,
    pub villager_display_name: String,
}

impl Wire for MobKilledEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.killer_entity_unique_id)?;
        io.var_i64(&mut self.victim_entity_unique_id)?;
        io.var_i32(&mut self.killer_entity_type)?;
        io.var_i32(&mut self.entity_damage_cause)?;
        io.var_i32(&mut self.villager_trade_tier)?;
        io.string(&mut self.villager_display_name)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CauldronUsedEvent {
    pub colour: u32,
    pub potion_id: i16,
    pub fill_level: i16,
}

impl Wire for CauldronUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.colour)?;
        io.i16(&mut self.potion_id)?;
        io.i16(&mut self.fill_level)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerDiedEvent {
    pub attacker_entity_id: i32,
    pub attacker_variant: i32,
    pub entity_damage_cause: i32,
    pub in_raid: bool,
}

impl Wire for PlayerDiedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.attacker_entity_id)?;
        io.var_i32(&mut self.attacker_variant)?;
        io.var_i32(&mut self.entity_damage_cause)?;
        io.bool(&mut self.in_raid)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossKilledEvent {
    pub boss_entity_unique_id: i64,
    pub player_party_size: i32,
    pub interaction_entity_type: i32,
}

impl Wire for BossKilledEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.boss_entity_unique_id)?;
        io.var_i32(&mut self.player_party_size)?;
        io.var_i32(&mut self.interaction_entity_type)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCommandEvent {
    pub agent_result: i32,
    pub data_value: i32,
    pub command: String,
    pub data_key: String,
    pub output: String,
}

impl Wire for AgentCommandEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.agent_result)?;
        io.var_i32(&mut self.data_value)?;
        io.string(&mut self.command)?;
        io.string(&mut self.data_key)?;
        io.string(&mut self.output)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCreatedEvent {}

impl Wire for AgentCreatedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatternRemovedEvent {}

impl Wire for PatternRemovedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlashCommandExecutedEvent {
    pub success_count: i32,
    pub message_count: i32,
    pub command_name: String,
    pub output_messages: String,
}

impl Wire for SlashCommandExecutedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.success_count)?;
        io.var_i32(&mut self.message_count)?;
        io.string(&mut self.command_name)?;
        io.string(&mut self.output_messages)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FishBucketedEvent {}

impl Wire for FishBucketedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobBornEvent {
    pub entity_type: i32,
    pub variant: i32,
    pub colour: u8,
}

impl Wire for MobBornEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.entity_type)?;
        io.var_i32(&mut self.variant)?;
        io.u8(&mut self.colour)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PetDiedEvent {}

impl Wire for PetDiedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CauldronInteractEvent {
    pub block_interaction_type: u8,
    pub item_id: i16,
}

impl Wire for CauldronInteractEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.block_interaction_type)?;
        io.i16(&mut self.item_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComposterInteractEvent {
    pub block_interaction_type: u8,
    pub item_id: i16,
}

impl Wire for ComposterInteractEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.block_interaction_type)?;
        io.i16(&mut self.item_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BellUsedEvent {
    pub item_id: i16,
}

impl Wire for BellUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.item_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityDefinitionTriggerEvent {
    pub event_name: String,
}

impl Wire for EntityDefinitionTriggerEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.event_name)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaidUpdateEvent {
    pub current_raid_wave: i32,
    pub total_raid_waves: i32,
    pub won_raid: bool,
}

impl Wire for RaidUpdateEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.current_raid_wave)?;
        io.var_i32(&mut self.total_raid_waves)?;
        io.bool(&mut self.won_raid)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementAnomalyEvent {}

impl Wire for MovementAnomalyEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementCorrectedEvent {}

impl Wire for MovementCorrectedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtractHoneyEvent {}

impl Wire for ExtractHoneyEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetBlockHitEvent {
    pub redstone_level: i32,
}

impl Wire for TargetBlockHitEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.redstone_level)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PiglinBarterEvent {
    pub item_id: i32,
    pub was_targeting_bartering_player: bool,
}

impl Wire for PiglinBarterEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.item_id)?;
        io.bool(&mut self.was_targeting_bartering_player)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaxedOrUnwaxedCopperEvent {
    pub copper_block_id: i32,
}

impl Wire for WaxedOrUnwaxedCopperEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.copper_block_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilderRuntimeActionEvent {
    pub action: String,
}

impl Wire for CodeBuilderRuntimeActionEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.action)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilderScoreboardEvent {
    pub objective_name: String,
    pub score: i32,
}

impl Wire for CodeBuilderScoreboardEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.objective_name)?;
        io.var_i32(&mut self.score)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StriderRiddenInLavaInOverworldEvent {}

impl Wire for StriderRiddenInLavaInOverworldEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SneakCloseToSculkSensorEvent {}

impl Wire for SneakCloseToSculkSensorEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarefulRestorationEvent {}

impl Wire for CarefulRestorationEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemUsedEvent {
    pub item_id: i16,
    pub item_aux: i32,
    pub use_method: i32,
    pub use_count: i32,
}

impl Wire for ItemUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.item_id)?;
        io.i32(&mut self.item_aux)?;
        io.i32(&mut self.use_method)?;
        io.i32(&mut self.use_count)?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EventData {
    AchievementAwardedEvent(Box<AchievementAwardedEvent>),
    EntityInteractEvent(Box<EntityInteractEvent>),
    PortalBuiltEvent(Box<PortalBuiltEvent>),
    PortalUsedEvent(Box<PortalUsedEvent>),
    MobKilledEvent(Box<MobKilledEvent>),
    CauldronUsedEvent(Box<CauldronUsedEvent>),
    PlayerDiedEvent(Box<PlayerDiedEvent>),
    BossKilledEvent(Box<BossKilledEvent>),
    AgentCommandEvent(Box<AgentCommandEvent>),
    AgentCreatedEvent(Box<AgentCreatedEvent>),
    PatternRemovedEvent(Box<PatternRemovedEvent>),
    SlashCommandExecutedEvent(Box<SlashCommandExecutedEvent>),
    FishBucketedEvent(Box<FishBucketedEvent>),
    MobBornEvent(Box<MobBornEvent>),
    PetDiedEvent(Box<PetDiedEvent>),
    CauldronInteractEvent(Box<CauldronInteractEvent>),
    ComposterInteractEvent(Box<ComposterInteractEvent>),
    BellUsedEvent(Box<BellUsedEvent>),
    EntityDefinitionTriggerEvent(Box<EntityDefinitionTriggerEvent>),
    RaidUpdateEvent(Box<RaidUpdateEvent>),
    MovementAnomalyEvent(Box<MovementAnomalyEvent>),
    MovementCorrectedEvent(Box<MovementCorrectedEvent>),
    ExtractHoneyEvent(Box<ExtractHoneyEvent>),
    TargetBlockHitEvent(Box<TargetBlockHitEvent>),
    PiglinBarterEvent(Box<PiglinBarterEvent>),
    WaxedOrUnwaxedCopperEvent(Box<WaxedOrUnwaxedCopperEvent>),
    CodeBuilderRuntimeActionEvent(Box<CodeBuilderRuntimeActionEvent>),
    CodeBuilderScoreboardEvent(Box<CodeBuilderScoreboardEvent>),
    StriderRiddenInLavaInOverworldEvent(Box<StriderRiddenInLavaInOverworldEvent>),
    SneakCloseToSculkSensorEvent(Box<SneakCloseToSculkSensorEvent>),
    CarefulRestorationEvent(Box<CarefulRestorationEvent>),
    ItemUsedEvent(Box<ItemUsedEvent>),
}
impl Default for EventData {
    fn default() -> Self {
        Self::AchievementAwardedEvent(Box::default())
    }
}
impl EventData {
    pub fn kind(&self) -> u32 {
        match self {
            Self::AchievementAwardedEvent(..) => 0,
            Self::EntityInteractEvent(..) => 1,
            Self::PortalBuiltEvent(..) => 2,
            Self::PortalUsedEvent(..) => 3,
            Self::MobKilledEvent(..) => 4,
            Self::CauldronUsedEvent(..) => 5,
            Self::PlayerDiedEvent(..) => 6,
            Self::BossKilledEvent(..) => 7,
            Self::AgentCommandEvent(..) => 8,
            Self::AgentCreatedEvent(..) => 9,
            Self::PatternRemovedEvent(..) => 10,
            Self::SlashCommandExecutedEvent(..) => 11,
            Self::FishBucketedEvent(..) => 12,
            Self::MobBornEvent(..) => 13,
            Self::PetDiedEvent(..) => 14,
            Self::CauldronInteractEvent(..) => 15,
            Self::ComposterInteractEvent(..) => 16,
            Self::BellUsedEvent(..) => 17,
            Self::EntityDefinitionTriggerEvent(..) => 18,
            Self::RaidUpdateEvent(..) => 19,
            Self::MovementAnomalyEvent(..) => 20,
            Self::MovementCorrectedEvent(..) => 21,
            Self::ExtractHoneyEvent(..) => 22,
            Self::TargetBlockHitEvent(..) => 23,
            Self::PiglinBarterEvent(..) => 24,
            Self::WaxedOrUnwaxedCopperEvent(..) => 25,
            Self::CodeBuilderRuntimeActionEvent(..) => 26,
            Self::CodeBuilderScoreboardEvent(..) => 27,
            Self::StriderRiddenInLavaInOverworldEvent(..) => 28,
            Self::SneakCloseToSculkSensorEvent(..) => 29,
            Self::CarefulRestorationEvent(..) => 30,
            Self::ItemUsedEvent(..) => 31,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::AchievementAwardedEvent(Box::default()),
            1 => Self::EntityInteractEvent(Box::default()),
            2 => Self::PortalBuiltEvent(Box::default()),
            3 => Self::PortalUsedEvent(Box::default()),
            4 => Self::MobKilledEvent(Box::default()),
            5 => Self::CauldronUsedEvent(Box::default()),
            6 => Self::PlayerDiedEvent(Box::default()),
            7 => Self::BossKilledEvent(Box::default()),
            8 => Self::AgentCommandEvent(Box::default()),
            9 => Self::AgentCreatedEvent(Box::default()),
            10 => Self::PatternRemovedEvent(Box::default()),
            11 => Self::SlashCommandExecutedEvent(Box::default()),
            12 => Self::FishBucketedEvent(Box::default()),
            13 => Self::MobBornEvent(Box::default()),
            14 => Self::PetDiedEvent(Box::default()),
            15 => Self::CauldronInteractEvent(Box::default()),
            16 => Self::ComposterInteractEvent(Box::default()),
            17 => Self::BellUsedEvent(Box::default()),
            18 => Self::EntityDefinitionTriggerEvent(Box::default()),
            19 => Self::RaidUpdateEvent(Box::default()),
            20 => Self::MovementAnomalyEvent(Box::default()),
            21 => Self::MovementCorrectedEvent(Box::default()),
            22 => Self::ExtractHoneyEvent(Box::default()),
            23 => Self::TargetBlockHitEvent(Box::default()),
            24 => Self::PiglinBarterEvent(Box::default()),
            25 => Self::WaxedOrUnwaxedCopperEvent(Box::default()),
            26 => Self::CodeBuilderRuntimeActionEvent(Box::default()),
            27 => Self::CodeBuilderScoreboardEvent(Box::default()),
            28 => Self::StriderRiddenInLavaInOverworldEvent(Box::default()),
            29 => Self::SneakCloseToSculkSensorEvent(Box::default()),
            30 => Self::CarefulRestorationEvent(Box::default()),
            31 => Self::ItemUsedEvent(Box::default()),
            _ => bail!("unknown EventData {kind}"),
        })
    }
    pub fn ordinal(&self) -> Result<u32> {
        match self {
            Self::AchievementAwardedEvent(..) => Ok(0),
            Self::EntityInteractEvent(..) => Ok(1),
            Self::PortalBuiltEvent(..) => Ok(2),
            Self::PortalUsedEvent(..) => Ok(3),
            Self::MobKilledEvent(..) => Ok(4),
            Self::CauldronUsedEvent(..) => Ok(5),
            Self::PlayerDiedEvent(..) => Ok(6),
            Self::BossKilledEvent(..) => Ok(7),
            Self::SlashCommandExecutedEvent(..) => Ok(8),
            Self::MobBornEvent(..) => Ok(9),
            Self::CauldronInteractEvent(..) => Ok(10),
            Self::ComposterInteractEvent(..) => Ok(11),
            Self::BellUsedEvent(..) => Ok(12),
            Self::EntityDefinitionTriggerEvent(..) => Ok(13),
            Self::RaidUpdateEvent(..) => Ok(14),
            Self::TargetBlockHitEvent(..) => Ok(15),
            Self::PiglinBarterEvent(..) => Ok(16),
            Self::WaxedOrUnwaxedCopperEvent(..) => Ok(17),
            Self::CodeBuilderRuntimeActionEvent(..) => Ok(18),
            Self::CodeBuilderScoreboardEvent(..) => Ok(19),
            Self::ItemUsedEvent(..) => Ok(20),
            Self::StriderRiddenInLavaInOverworldEvent(..) => Ok(21),
            Self::SneakCloseToSculkSensorEvent(..) => Ok(21),
            Self::CarefulRestorationEvent(..) => Ok(21),
            _ => bail!("no event ordinal"),
        }
    }
}

impl Wire for EventData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        match self {
            Self::AchievementAwardedEvent(x) => x.marshal(io),
            Self::EntityInteractEvent(x) => x.marshal(io),
            Self::PortalBuiltEvent(x) => x.marshal(io),
            Self::PortalUsedEvent(x) => x.marshal(io),
            Self::MobKilledEvent(x) => x.marshal(io),
            Self::CauldronUsedEvent(x) => x.marshal(io),
            Self::PlayerDiedEvent(x) => x.marshal(io),
            Self::BossKilledEvent(x) => x.marshal(io),
            Self::AgentCommandEvent(x) => x.marshal(io),
            Self::AgentCreatedEvent(x) => x.marshal(io),
            Self::PatternRemovedEvent(x) => x.marshal(io),
            Self::SlashCommandExecutedEvent(x) => x.marshal(io),
            Self::FishBucketedEvent(x) => x.marshal(io),
            Self::MobBornEvent(x) => x.marshal(io),
            Self::PetDiedEvent(x) => x.marshal(io),
            Self::CauldronInteractEvent(x) => x.marshal(io),
            Self::ComposterInteractEvent(x) => x.marshal(io),
            Self::BellUsedEvent(x) => x.marshal(io),
            Self::EntityDefinitionTriggerEvent(x) => x.marshal(io),
            Self::RaidUpdateEvent(x) => x.marshal(io),
            Self::MovementAnomalyEvent(x) => x.marshal(io),
            Self::MovementCorrectedEvent(x) => x.marshal(io),
            Self::ExtractHoneyEvent(x) => x.marshal(io),
            Self::TargetBlockHitEvent(x) => x.marshal(io),
            Self::PiglinBarterEvent(x) => x.marshal(io),
            Self::WaxedOrUnwaxedCopperEvent(x) => x.marshal(io),
            Self::CodeBuilderRuntimeActionEvent(x) => x.marshal(io),
            Self::CodeBuilderScoreboardEvent(x) => x.marshal(io),
            Self::StriderRiddenInLavaInOverworldEvent(x) => x.marshal(io),
            Self::SneakCloseToSculkSensorEvent(x) => x.marshal(io),
            Self::CarefulRestorationEvent(x) => x.marshal(io),
            Self::ItemUsedEvent(x) => x.marshal(io),
        }
    }
}
