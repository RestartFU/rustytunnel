use super::*;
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
#[derive(Clone, Debug, PartialEq)]
pub enum ShapeData {
    LastShape(Box<LastShape>),
    ArrowShape(Box<ArrowShape>),
    TextShape(Box<TextShape>),
    BoxShape(Box<BoxShape>),
    LineShape(Box<LineShape>),
    SphereShape(Box<SphereShape>),
    CylinderShape(Box<CylinderShape>),
    PyramidShape(Box<PyramidShape>),
    EllipsoidShape(Box<EllipsoidShape>),
    ConeShape(Box<ConeShape>),
}
impl Default for ShapeData {
    fn default() -> Self {
        Self::LastShape(Box::default())
    }
}
impl ShapeData {
    pub fn kind(&self) -> u32 {
        match self {
            Self::LastShape(..) => 0,
            Self::ArrowShape(..) => 1,
            Self::TextShape(..) => 2,
            Self::BoxShape(..) => 3,
            Self::LineShape(..) => 4,
            Self::SphereShape(..) => 5,
            Self::CylinderShape(..) => 6,
            Self::PyramidShape(..) => 7,
            Self::EllipsoidShape(..) => 8,
            Self::ConeShape(..) => 9,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::LastShape(Box::default()),
            1 => Self::ArrowShape(Box::default()),
            2 => Self::TextShape(Box::default()),
            3 => Self::BoxShape(Box::default()),
            4 => Self::LineShape(Box::default()),
            5 => Self::SphereShape(Box::default()),
            6 => Self::CylinderShape(Box::default()),
            7 => Self::PyramidShape(Box::default()),
            8 => Self::EllipsoidShape(Box::default()),
            9 => Self::ConeShape(Box::default()),
            _ => bail!("unknown ShapeData {kind}"),
        })
    }
}
impl Wire for ShapeData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = self.kind();
        io.var_u32(&mut k)?;
        if io.reading() {
            *self = Self::from_kind(k)?;
        }
        match self {
            Self::LastShape(x) => x.marshal(io),
            Self::ArrowShape(x) => x.marshal(io),
            Self::TextShape(x) => x.marshal(io),
            Self::BoxShape(x) => x.marshal(io),
            Self::LineShape(x) => x.marshal(io),
            Self::SphereShape(x) => x.marshal(io),
            Self::CylinderShape(x) => x.marshal(io),
            Self::PyramidShape(x) => x.marshal(io),
            Self::EllipsoidShape(x) => x.marshal(io),
            Self::ConeShape(x) => x.marshal(io),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum StackRequestAction {
    TakeStackRequestAction(Box<TakeStackRequestAction>),
    PlaceStackRequestAction(Box<PlaceStackRequestAction>),
    SwapStackRequestAction(Box<SwapStackRequestAction>),
    DropStackRequestAction(Box<DropStackRequestAction>),
    DestroyStackRequestAction(Box<DestroyStackRequestAction>),
    ConsumeStackRequestAction(Box<ConsumeStackRequestAction>),
    CreateStackRequestAction(Box<CreateStackRequestAction>),
    LabTableCombineStackRequestAction(Box<LabTableCombineStackRequestAction>),
    BeaconPaymentStackRequestAction(Box<BeaconPaymentStackRequestAction>),
    MineBlockStackRequestAction(Box<MineBlockStackRequestAction>),
    CraftRecipeStackRequestAction(Box<CraftRecipeStackRequestAction>),
    AutoCraftRecipeStackRequestAction(Box<AutoCraftRecipeStackRequestAction>),
    CraftCreativeStackRequestAction(Box<CraftCreativeStackRequestAction>),
    CraftRecipeOptionalStackRequestAction(Box<CraftRecipeOptionalStackRequestAction>),
    CraftGrindstoneRecipeStackRequestAction(Box<CraftGrindstoneRecipeStackRequestAction>),
    CraftLoomRecipeStackRequestAction(Box<CraftLoomRecipeStackRequestAction>),
    CraftDiscPressStackRequestAction(Box<CraftDiscPressStackRequestAction>),
    CraftNonImplementedStackRequestAction(Box<CraftNonImplementedStackRequestAction>),
    CraftResultsDeprecatedStackRequestAction(Box<CraftResultsDeprecatedStackRequestAction>),
}
impl Default for StackRequestAction {
    fn default() -> Self {
        Self::TakeStackRequestAction(Box::default())
    }
}
impl StackRequestAction {
    pub fn kind(&self) -> u32 {
        match self {
            Self::TakeStackRequestAction(..) => 0,
            Self::PlaceStackRequestAction(..) => 1,
            Self::SwapStackRequestAction(..) => 2,
            Self::DropStackRequestAction(..) => 3,
            Self::DestroyStackRequestAction(..) => 4,
            Self::ConsumeStackRequestAction(..) => 5,
            Self::CreateStackRequestAction(..) => 6,
            Self::LabTableCombineStackRequestAction(..) => 9,
            Self::BeaconPaymentStackRequestAction(..) => 10,
            Self::MineBlockStackRequestAction(..) => 11,
            Self::CraftRecipeStackRequestAction(..) => 12,
            Self::AutoCraftRecipeStackRequestAction(..) => 13,
            Self::CraftCreativeStackRequestAction(..) => 14,
            Self::CraftRecipeOptionalStackRequestAction(..) => 15,
            Self::CraftGrindstoneRecipeStackRequestAction(..) => 16,
            Self::CraftLoomRecipeStackRequestAction(..) => 17,
            Self::CraftDiscPressStackRequestAction(..) => 18,
            Self::CraftNonImplementedStackRequestAction(..) => 19,
            Self::CraftResultsDeprecatedStackRequestAction(..) => 20,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::TakeStackRequestAction(Box::default()),
            1 => Self::PlaceStackRequestAction(Box::default()),
            2 => Self::SwapStackRequestAction(Box::default()),
            3 => Self::DropStackRequestAction(Box::default()),
            4 => Self::DestroyStackRequestAction(Box::default()),
            5 => Self::ConsumeStackRequestAction(Box::default()),
            6 => Self::CreateStackRequestAction(Box::default()),
            9 => Self::LabTableCombineStackRequestAction(Box::default()),
            10 => Self::BeaconPaymentStackRequestAction(Box::default()),
            11 => Self::MineBlockStackRequestAction(Box::default()),
            12 => Self::CraftRecipeStackRequestAction(Box::default()),
            13 => Self::AutoCraftRecipeStackRequestAction(Box::default()),
            14 => Self::CraftCreativeStackRequestAction(Box::default()),
            15 => Self::CraftRecipeOptionalStackRequestAction(Box::default()),
            16 => Self::CraftGrindstoneRecipeStackRequestAction(Box::default()),
            17 => Self::CraftLoomRecipeStackRequestAction(Box::default()),
            18 => Self::CraftDiscPressStackRequestAction(Box::default()),
            19 => Self::CraftNonImplementedStackRequestAction(Box::default()),
            20 => Self::CraftResultsDeprecatedStackRequestAction(Box::default()),
            _ => bail!("unknown StackRequestAction {kind}"),
        })
    }
}
impl Wire for StackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = self.kind();
        let mut id = k as u8;
        if k > 8 {
            k -= 2;
        }
        io.var_u32(&mut k)?;
        io.u8(&mut id)?;
        if io.reading() {
            if k >= 7 {
                k = k.checked_add(2).context("invalid action")?;
            }
            *self = Self::from_kind(k)?;
        }
        match self {
            Self::TakeStackRequestAction(x) => x.marshal(io),
            Self::PlaceStackRequestAction(x) => x.marshal(io),
            Self::SwapStackRequestAction(x) => x.marshal(io),
            Self::DropStackRequestAction(x) => x.marshal(io),
            Self::DestroyStackRequestAction(x) => x.marshal(io),
            Self::ConsumeStackRequestAction(x) => x.marshal(io),
            Self::CreateStackRequestAction(x) => x.marshal(io),
            Self::LabTableCombineStackRequestAction(x) => x.marshal(io),
            Self::BeaconPaymentStackRequestAction(x) => x.marshal(io),
            Self::MineBlockStackRequestAction(x) => x.marshal(io),
            Self::CraftRecipeStackRequestAction(x) => x.marshal(io),
            Self::AutoCraftRecipeStackRequestAction(x) => x.marshal(io),
            Self::CraftCreativeStackRequestAction(x) => x.marshal(io),
            Self::CraftRecipeOptionalStackRequestAction(x) => x.marshal(io),
            Self::CraftGrindstoneRecipeStackRequestAction(x) => x.marshal(io),
            Self::CraftLoomRecipeStackRequestAction(x) => x.marshal(io),
            Self::CraftDiscPressStackRequestAction(x) => x.marshal(io),
            Self::CraftNonImplementedStackRequestAction(x) => x.marshal(io),
            Self::CraftResultsDeprecatedStackRequestAction(x) => x.marshal(io),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum InventoryTransactionData {
    NormalTransactionData(Box<NormalTransactionData>),
    MismatchTransactionData(Box<MismatchTransactionData>),
    UseItemTransactionData(Box<UseItemTransactionData>),
    UseItemOnEntityTransactionData(Box<UseItemOnEntityTransactionData>),
    ReleaseItemTransactionData(Box<ReleaseItemTransactionData>),
}
impl Default for InventoryTransactionData {
    fn default() -> Self {
        Self::NormalTransactionData(Box::default())
    }
}
impl InventoryTransactionData {
    pub fn kind(&self) -> u32 {
        match self {
            Self::NormalTransactionData(..) => 0,
            Self::MismatchTransactionData(..) => 1,
            Self::UseItemTransactionData(..) => 2,
            Self::UseItemOnEntityTransactionData(..) => 3,
            Self::ReleaseItemTransactionData(..) => 4,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::NormalTransactionData(Box::default()),
            1 => Self::MismatchTransactionData(Box::default()),
            2 => Self::UseItemTransactionData(Box::default()),
            3 => Self::UseItemOnEntityTransactionData(Box::default()),
            4 => Self::ReleaseItemTransactionData(Box::default()),
            _ => bail!("unknown InventoryTransactionData {kind}"),
        })
    }
    pub fn tag(&mut self, io: &mut Io) -> Result<()> {
        let mut k = self.kind();
        io.var_u32(&mut k)?;
        if io.reading() {
            *self = Self::from_kind(k)?;
        }
        Ok(())
    }
}
impl Wire for InventoryTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        match self {
            Self::NormalTransactionData(x) => x.marshal(io),
            Self::MismatchTransactionData(x) => x.marshal(io),
            Self::UseItemTransactionData(x) => x.marshal(io),
            Self::UseItemOnEntityTransactionData(x) => x.marshal(io),
            Self::ReleaseItemTransactionData(x) => x.marshal(io),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ItemDescriptor {
    InvalidItemDescriptor(Box<InvalidItemDescriptor>),
    DefaultItemDescriptor(Box<DefaultItemDescriptor>),
    MoLangItemDescriptor(Box<MoLangItemDescriptor>),
    ItemTagItemDescriptor(Box<ItemTagItemDescriptor>),
}
impl Default for ItemDescriptor {
    fn default() -> Self {
        Self::InvalidItemDescriptor(Box::default())
    }
}
impl ItemDescriptor {
    pub fn kind(&self) -> u32 {
        match self {
            Self::InvalidItemDescriptor(..) => 0,
            Self::DefaultItemDescriptor(..) => 1,
            Self::MoLangItemDescriptor(..) => 2,
            Self::ItemTagItemDescriptor(..) => 3,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::InvalidItemDescriptor(Box::default()),
            1 => Self::DefaultItemDescriptor(Box::default()),
            2 => Self::MoLangItemDescriptor(Box::default()),
            3 => Self::ItemTagItemDescriptor(Box::default()),
            _ => bail!("unknown ItemDescriptor {kind}"),
        })
    }
}
impl Wire for ItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        match self {
            Self::InvalidItemDescriptor(x) => x.marshal(io),
            Self::DefaultItemDescriptor(x) => x.marshal(io),
            Self::MoLangItemDescriptor(x) => x.marshal(io),
            Self::ItemTagItemDescriptor(x) => x.marshal(io),
        }
    }
}
