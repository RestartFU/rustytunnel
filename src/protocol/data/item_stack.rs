use crate::protocol::*;

pub mod constants {
    pub const FILTER_CAUSE_SERVER_CHAT_PUBLIC: i32 = 0;
    pub const FILTER_CAUSE_SERVER_CHAT_WHISPER: i32 = 1;
    pub const FILTER_CAUSE_SIGN_TEXT: i32 = 2;
    pub const FILTER_CAUSE_ANVIL_TEXT: i32 = 3;
    pub const FILTER_CAUSE_BOOK_AND_QUILL_TEXT: i32 = 4;
    pub const FILTER_CAUSE_COMMAND_BLOCK_TEXT: i32 = 5;
    pub const FILTER_CAUSE_BLOCK_ACTOR_DATA_TEXT: i32 = 6;
    pub const FILTER_CAUSE_JOIN_EVENT_TEXT: i32 = 7;
    pub const FILTER_CAUSE_LEAVE_EVENT_TEXT: i32 = 8;
    pub const FILTER_CAUSE_SLASH_COMMAND_CHAT: i32 = 9;
    pub const FILTER_CAUSE_CARTOGRAPHY_TEXT: i32 = 10;
    pub const FILTER_CAUSE_KICK_COMMAND: i32 = 11;
    pub const FILTER_CAUSE_TITLE_COMMAND: i32 = 12;
    pub const FILTER_CAUSE_SUMMON_COMMAND: i32 = 13;
    pub const ITEM_STACK_RESPONSE_STATUS_OK: i32 = 0;
    pub const ITEM_STACK_RESPONSE_STATUS_ERROR: i32 = 1;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_REQUEST_ACTION_TYPE: i32 = 2;
    pub const ITEM_STACK_RESPONSE_STATUS_ACTION_REQUEST_NOT_ALLOWED: i32 = 3;
    pub const ITEM_STACK_RESPONSE_STATUS_SCREEN_HANDLER_END_REQUEST_FAILED: i32 = 4;
    pub const ITEM_STACK_RESPONSE_STATUS_ITEM_REQUEST_ACTION_HANDLER_COMMIT_FAILED: i32 = 5;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_REQUEST_CRAFT_ACTION_TYPE: i32 = 6;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_CRAFT_REQUEST: i32 = 7;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_CRAFT_REQUEST_SCREEN: i32 = 8;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_CRAFT_RESULT: i32 = 9;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_CRAFT_RESULT_INDEX: i32 = 10;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_CRAFT_RESULT_ITEM: i32 = 11;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_ITEM_NET_ID: i32 = 12;
    pub const ITEM_STACK_RESPONSE_STATUS_MISSING_CREATED_OUTPUT_CONTAINER: i32 = 13;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_SET_CREATED_ITEM_OUTPUT_SLOT: i32 = 14;
    pub const ITEM_STACK_RESPONSE_STATUS_REQUEST_ALREADY_IN_PROGRESS: i32 = 15;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_INIT_SPARSE_CONTAINER: i32 = 16;
    pub const ITEM_STACK_RESPONSE_STATUS_RESULT_TRANSFER_FAILED: i32 = 17;
    pub const ITEM_STACK_RESPONSE_STATUS_EXPECTED_ITEM_SLOT_NOT_FULLY_CONSUMED: i32 = 18;
    pub const ITEM_STACK_RESPONSE_STATUS_EXPECTED_ANYWHERE_ITEM_NOT_FULLY_CONSUMED: i32 = 19;
    pub const ITEM_STACK_RESPONSE_STATUS_ITEM_ALREADY_CONSUMED_FROM_SLOT: i32 = 20;
    pub const ITEM_STACK_RESPONSE_STATUS_CONSUMED_TOO_MUCH_FROM_SLOT: i32 = 21;
    pub const ITEM_STACK_RESPONSE_STATUS_MISMATCH_SLOT_EXPECTED_CONSUMED_ITEM: i32 = 22;
    pub const ITEM_STACK_RESPONSE_STATUS_MISMATCH_SLOT_EXPECTED_CONSUMED_ITEM_NET_ID_VARIANT: i32 =
        23;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_MATCH_EXPECTED_SLOT_CONSUMED_ITEM: i32 = 24;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_MATCH_EXPECTED_ALLOWED_ANYWHERE_CONSUMED_ITEM:
        i32 = 25;
    pub const ITEM_STACK_RESPONSE_STATUS_CONSUMED_ITEM_OUT_OF_ALLOWED_SLOT_RANGE: i32 = 26;
    pub const ITEM_STACK_RESPONSE_STATUS_CONSUMED_ITEM_NOT_ALLOWED: i32 = 27;
    pub const ITEM_STACK_RESPONSE_STATUS_PLAYER_NOT_IN_CREATIVE_MODE: i32 = 28;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_EXPERIMENTAL_RECIPE_REQUEST: i32 = 29;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_CRAFT_CREATIVE: i32 = 30;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_GET_LEVEL_RECIPE: i32 = 31;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_FIND_RECIPE_BY_NET_ID: i32 = 32;
    pub const ITEM_STACK_RESPONSE_STATUS_MISMATCHED_CRAFTING_SIZE: i32 = 33;
    pub const ITEM_STACK_RESPONSE_STATUS_MISSING_INPUT_SPARSE_CONTAINER: i32 = 34;
    pub const ITEM_STACK_RESPONSE_STATUS_MISMATCHED_RECIPE_FOR_INPUT_GRID_ITEMS: i32 = 35;
    pub const ITEM_STACK_RESPONSE_STATUS_EMPTY_CRAFT_RESULTS: i32 = 36;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_ENCHANT: i32 = 37;
    pub const ITEM_STACK_RESPONSE_STATUS_MISSING_INPUT_ITEM: i32 = 38;
    pub const ITEM_STACK_RESPONSE_STATUS_INSUFFICIENT_PLAYER_LEVEL_TO_ENCHANT: i32 = 39;
    pub const ITEM_STACK_RESPONSE_STATUS_MISSING_MATERIAL_ITEM: i32 = 40;
    pub const ITEM_STACK_RESPONSE_STATUS_MISSING_ACTOR: i32 = 41;
    pub const ITEM_STACK_RESPONSE_STATUS_UNKNOWN_PRIMARY_EFFECT: i32 = 42;
    pub const ITEM_STACK_RESPONSE_STATUS_PRIMARY_EFFECT_OUT_OF_RANGE: i32 = 43;
    pub const ITEM_STACK_RESPONSE_STATUS_PRIMARY_EFFECT_UNAVAILABLE: i32 = 44;
    pub const ITEM_STACK_RESPONSE_STATUS_SECONDARY_EFFECT_OUT_OF_RANGE: i32 = 45;
    pub const ITEM_STACK_RESPONSE_STATUS_SECONDARY_EFFECT_UNAVAILABLE: i32 = 46;
    pub const ITEM_STACK_RESPONSE_STATUS_DST_CONTAINER_EQUAL_TO_CREATED_OUTPUT_CONTAINER: i32 = 47;
    pub const ITEM_STACK_RESPONSE_STATUS_DST_CONTAINER_AND_SLOT_EQUAL_TO_SRC_CONTAINER_AND_SLOT:
        i32 = 48;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_VALIDATE_SRC_SLOT: i32 = 49;
    pub const ITEM_STACK_RESPONSE_STATUS_FAILED_TO_VALIDATE_DST_SLOT: i32 = 50;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_ADJUSTED_AMOUNT: i32 = 51;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_ITEM_SET_TYPE: i32 = 52;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_TRANSFER_AMOUNT: i32 = 53;
    pub const ITEM_STACK_RESPONSE_STATUS_CANNOT_SWAP_ITEM: i32 = 54;
    pub const ITEM_STACK_RESPONSE_STATUS_CANNOT_PLACE_ITEM: i32 = 55;
    pub const ITEM_STACK_RESPONSE_STATUS_UNHANDLED_ITEM_SET_TYPE: i32 = 56;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_REMOVED_AMOUNT: i32 = 57;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_REGION: i32 = 58;
    pub const ITEM_STACK_RESPONSE_STATUS_CANNOT_DROP_ITEM: i32 = 59;
    pub const ITEM_STACK_RESPONSE_STATUS_CANNOT_DESTROY_ITEM: i32 = 60;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_SOURCE_CONTAINER: i32 = 61;
    pub const ITEM_STACK_RESPONSE_STATUS_ITEM_NOT_CONSUMED: i32 = 62;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_NUM_CRAFTS: i32 = 63;
    pub const ITEM_STACK_RESPONSE_STATUS_INVALID_CRAFT_RESULT_STACK_SIZE: i32 = 64;
    pub const ITEM_STACK_RESPONSE_STATUS_CANNOT_REMOVE_ITEM: i32 = 65;
    pub const ITEM_STACK_RESPONSE_STATUS_CANNOT_CONSUME_ITEM: i32 = 66;
    pub const ITEM_STACK_RESPONSE_STATUS_SCREEN_STACK_ERROR: i32 = 67;
    pub const STACK_REQUEST_ACTION_TAKE: i32 = 0;
    pub const STACK_REQUEST_ACTION_PLACE: i32 = 1;
    pub const STACK_REQUEST_ACTION_SWAP: i32 = 2;
    pub const STACK_REQUEST_ACTION_DROP: i32 = 3;
    pub const STACK_REQUEST_ACTION_DESTROY: i32 = 4;
    pub const STACK_REQUEST_ACTION_CONSUME: i32 = 5;
    pub const STACK_REQUEST_ACTION_CREATE: i32 = 6;
    pub const STACK_REQUEST_ACTION_PLACE_IN_CONTAINER: i32 = 7;
    pub const STACK_REQUEST_ACTION_TAKE_OUT_CONTAINER: i32 = 8;
    pub const STACK_REQUEST_ACTION_LAB_TABLE_COMBINE: i32 = 9;
    pub const STACK_REQUEST_ACTION_BEACON_PAYMENT: i32 = 10;
    pub const STACK_REQUEST_ACTION_MINE_BLOCK: i32 = 11;
    pub const STACK_REQUEST_ACTION_CRAFT_RECIPE: i32 = 12;
    pub const STACK_REQUEST_ACTION_CRAFT_RECIPE_AUTO: i32 = 13;
    pub const STACK_REQUEST_ACTION_CRAFT_CREATIVE: i32 = 14;
    pub const STACK_REQUEST_ACTION_CRAFT_RECIPE_OPTIONAL: i32 = 15;
    pub const STACK_REQUEST_ACTION_CRAFT_GRINDSTONE: i32 = 16;
    pub const STACK_REQUEST_ACTION_CRAFT_LOOM: i32 = 17;
    pub const STACK_REQUEST_ACTION_CRAFT_DISC_PRESS: i32 = 18;
    pub const STACK_REQUEST_ACTION_CRAFT_NON_IMPLEMENTED_DEPRECATED: i32 = 19;
    pub const STACK_REQUEST_ACTION_CRAFT_RESULTS_DEPRECATED: i32 = 20;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackRequestData {
    pub request_id: i32,
    pub actions: Vec<StackRequestAction>,
    pub filter_strings: Vec<String>,
    pub filter_cause: i32,
}

impl Wire for ItemStackRequestData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.request_id)?;
        io.slice(&mut self.actions, |v, io| v.marshal(io))?;
        io.slice(&mut self.filter_strings, |v, io| io.string(v))?;
        io.i32(&mut self.filter_cause)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackResponseData {
    pub status: u8,
    pub request_id: i32,
    pub container_info: Vec<StackResponseContainerInfo>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackResponseContainerInfo {
    pub container: FullContainerName,
    pub slot_info: Vec<StackResponseSlotInfo>,
}

impl Wire for StackResponseContainerInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.container.marshal(io)?;
        io.slice(&mut self.slot_info, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackResponseSlotInfo {
    pub slot: u8,
    pub hotbar_slot: u8,
    pub count: u8,
    pub stack_network_id: i32,
    pub custom_name: String,
    pub filtered_custom_name: Option<String>,
    pub durability_correction: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransferStackRequestAction {
    pub count: u8,
    pub source: StackRequestSlotInfo,
    pub destination: StackRequestSlotInfo,
}

impl Wire for TransferStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.count)?;
        self.source.marshal(io)?;
        self.destination.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeStackRequestAction {
    pub transfer_stack_request_action: TransferStackRequestAction,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaceStackRequestAction {
    pub transfer_stack_request_action: TransferStackRequestAction,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwapStackRequestAction {
    pub source: StackRequestSlotInfo,
    pub destination: StackRequestSlotInfo,
}

impl Wire for SwapStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.source.marshal(io)?;
        self.destination.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropStackRequestAction {
    pub count: u8,
    pub source: StackRequestSlotInfo,
    pub randomly: bool,
}

impl Wire for DropStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.count)?;
        self.source.marshal(io)?;
        io.bool(&mut self.randomly)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DestroyStackRequestAction {
    pub count: u8,
    pub source: StackRequestSlotInfo,
}

impl Wire for DestroyStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.count)?;
        self.source.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsumeStackRequestAction {
    pub destroy_stack_request_action: DestroyStackRequestAction,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateStackRequestAction {
    pub results_slot: u8,
}

impl Wire for CreateStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.results_slot)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabTableCombineStackRequestAction {}

impl Wire for LabTableCombineStackRequestAction {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BeaconPaymentStackRequestAction {
    pub primary_effect: i32,
    pub secondary_effect: i32,
}

impl Wire for BeaconPaymentStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.primary_effect)?;
        io.var_i32(&mut self.secondary_effect)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MineBlockStackRequestAction {
    pub hotbar_slot: i32,
    pub predicted_durability: i32,
    pub stack_network_id: i32,
}

impl Wire for MineBlockStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.hotbar_slot)?;
        io.var_i32(&mut self.predicted_durability)?;
        io.i32(&mut self.stack_network_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftRecipeStackRequestAction {
    pub recipe_network_id: u32,
    pub number_of_crafts: u8,
}

impl Wire for CraftRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.recipe_network_id)?;
        io.u8(&mut self.number_of_crafts)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutoCraftRecipeStackRequestAction {
    pub recipe_network_id: u32,
    pub number_of_crafts: u8,
    pub ingredients: Vec<ItemDescriptorCount>,
}

impl Wire for AutoCraftRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.recipe_network_id)?;
        io.u8(&mut self.number_of_crafts)?;
        io.slice(&mut self.ingredients, |v, io| {
            io.stack_request_item_descriptor_count(v)
        })?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftCreativeStackRequestAction {
    pub creative_item_network_id: u32,
    pub number_of_crafts: u8,
}

impl Wire for CraftCreativeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.creative_item_network_id)?;
        io.u8(&mut self.number_of_crafts)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftRecipeOptionalStackRequestAction {
    pub recipe_network_id: u32,
    pub filter_string_index: i32,
}

impl Wire for CraftRecipeOptionalStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.recipe_network_id)?;
        io.i32(&mut self.filter_string_index)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftGrindstoneRecipeStackRequestAction {
    pub recipe_network_id: u32,
    pub number_of_crafts: u8,
    pub cost: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftLoomRecipeStackRequestAction {
    pub pattern: String,
    pub times_crafted: u8,
}

impl Wire for CraftLoomRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.pattern)?;
        io.u8(&mut self.times_crafted)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftDiscPressStackRequestAction {
    pub track_sound_event_id: String,
    pub number_of_crafts: u8,
}

impl Wire for CraftDiscPressStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.track_sound_event_id)?;
        io.u8(&mut self.number_of_crafts)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftNonImplementedStackRequestAction {}

impl Wire for CraftNonImplementedStackRequestAction {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftResultsDeprecatedStackRequestAction {
    pub result_items: Vec<StackRequestItem>,
    pub times_crafted: u8,
}

impl Wire for CraftResultsDeprecatedStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.result_items, |v, io| v.marshal(io))?;
        io.u8(&mut self.times_crafted)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackRequestSlotInfo {
    pub container: FullContainerName,
    pub slot: u8,
    pub stack_network_id: i32,
}

impl Wire for TakeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.transfer_stack_request_action.marshal(io)?;
        Ok(())
    }
}

impl Wire for PlaceStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.transfer_stack_request_action.marshal(io)?;
        Ok(())
    }
}

impl Wire for ConsumeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.destroy_stack_request_action.marshal(io)?;
        Ok(())
    }
}

impl Wire for ItemStackResponseData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.status)?;
        io.var_i32(&mut self.request_id)?;
        let mut has = !self.container_info.is_empty();
        io.bool(&mut has)?;
        if has {
            io.slice(&mut self.container_info, Wire::marshal)?;
        }
        Ok(())
    }
}

impl Wire for StackResponseSlotInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.slot)?;
        io.u8(&mut self.hotbar_slot)?;
        io.u8(&mut self.count)?;
        let mut id = (self.stack_network_id > 0).then_some(self.stack_network_id);
        io.optional(&mut id, |v, io| io.var_i32(v))?;
        self.stack_network_id = id.unwrap_or_default();
        io.string(&mut self.custom_name)?;
        io.optional(&mut self.filtered_custom_name, |v, io| io.string(v))?;
        io.var_i32(&mut self.durability_correction)?;
        ensure!(
            i16::try_from(self.durability_correction).is_ok(),
            "invalid StackResponseSlotInfo"
        );
        Ok(())
    }
}

impl Wire for CraftGrindstoneRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        {
            let mut x = self.recipe_network_id as _;
            io.i32(&mut x)?;
            self.recipe_network_id = x as _;
        }
        io.u8(&mut self.number_of_crafts)?;
        io.var_i32(&mut self.cost)?;
        Ok(())
    }
}

impl Wire for StackRequestSlotInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.container.marshal(io)?;
        io.u8(&mut self.slot)?;
        io.i32(&mut self.stack_network_id)?;
        Ok(())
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
