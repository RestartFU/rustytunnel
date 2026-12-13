use crate::protocol::*;

pub mod constants {
    pub const INVENTORY_TRANSACTION_TYPE_NORMAL: i32 = 0;
    pub const INVENTORY_TRANSACTION_TYPE_MISMATCH: i32 = 1;
    pub const INVENTORY_TRANSACTION_TYPE_USE_ITEM: i32 = 2;
    pub const INVENTORY_TRANSACTION_TYPE_USE_ITEM_ON_ENTITY: i32 = 3;
    pub const INVENTORY_TRANSACTION_TYPE_RELEASE_ITEM: i32 = 4;

    pub const INVENTORY_ACTION_SOURCE_CONTAINER: i32 = 0;
    pub const INVENTORY_ACTION_SOURCE_WORLD: i32 = 2;
    pub const INVENTORY_ACTION_SOURCE_CREATIVE: i32 = 3;
    pub const INVENTORY_ACTION_SOURCE_TODO: i32 = 99999;
    pub const WINDOW_ID_INVENTORY: i32 = 0;
    pub const WINDOW_ID_OFF_HAND: i32 = 119;
    pub const WINDOW_ID_ARMOUR: i32 = 120;
    pub const WINDOW_IDUI: i32 = 124;
    pub const USE_ITEM_ACTION_CLICK_BLOCK: i32 = 0;
    pub const USE_ITEM_ACTION_CLICK_AIR: i32 = 1;
    pub const USE_ITEM_ACTION_BREAK_BLOCK: i32 = 2;
    pub const USE_ITEM_ACTION_USE_AS_ATTACK: i32 = 3;
    pub const TRIGGER_TYPE_UNKNOWN: i32 = 0;
    pub const TRIGGER_TYPE_PLAYER_INPUT: i32 = 1;
    pub const TRIGGER_TYPE_SIMULATION_TICK: i32 = 2;
    pub const CLIENT_PREDICTION_FAILURE: i32 = 0;
    pub const CLIENT_PREDICTION_SUCCESS: i32 = 1;
    pub const CLIENT_COOLDOWN_STATE_OFF: i32 = 0;
    pub const CLIENT_COOLDOWN_STATE_ON: i32 = 1;
    pub const HAND_SLOT_MAIN_HAND: i32 = 0;
    pub const HAND_SLOT_OFF_HAND: i32 = 1;
    pub const USE_ITEM_ON_ENTITY_ACTION_INTERACT: i32 = 0;
    pub const USE_ITEM_ON_ENTITY_ACTION_ATTACK: i32 = 1;
    pub const RELEASE_ITEM_ACTION_RELEASE: i32 = 0;
    pub const RELEASE_ITEM_ACTION_CONSUME: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventoryAction {
    pub source_type: u32,
    pub window_id: Option<i8>,
    pub source_flags: Option<u32>,
    pub inventory_slot: u32,
    pub old_item: ItemInstance,
    pub new_item: ItemInstance,
}

impl Wire for InventoryAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.source_type)?;
        io.optional(&mut self.window_id, |v, io| io.i8(v))?;
        io.optional(&mut self.source_flags, |v, io| io.var_u32(v))?;
        io.var_u32(&mut self.inventory_slot)?;
        self.old_item.marshal(io)?;
        self.new_item.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NormalTransactionData {}

impl Wire for NormalTransactionData {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MismatchTransactionData {}

impl Wire for MismatchTransactionData {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UseItemTransactionData {
    pub legacy_request_id: i32,
    pub legacy_set_item_slots: Option<Vec<LegacySetItemSlot>>,
    pub actions: Vec<InventoryAction>,
    pub action_type: u32,
    pub trigger_type: u32,
    pub block_position: BlockPos,
    pub block_face: i32,
    pub hot_bar_slot: i32,
    pub hand: u8,
    pub held_item: ItemInstance,
    pub position: Vec3,
    pub clicked_position: Vec3,
    pub block_runtime_id: u32,
    pub client_prediction: u8,
    pub client_cooldown_state: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UseItemOnEntityTransactionData {
    pub target_entity_runtime_id: u64,
    pub action_type: i32,
    pub hot_bar_slot: i32,
    pub hand: u8,
    pub held_item: ItemInstance,
    pub position: Vec3,
    pub clicked_position: Vec3,
}

impl Wire for UseItemOnEntityTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.target_entity_runtime_id)?;
        io.var_i32(&mut self.action_type)?;
        io.var_i32(&mut self.hot_bar_slot)?;
        io.u8(&mut self.hand)?;
        self.held_item.marshal(io)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.clicked_position)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReleaseItemTransactionData {
    pub action_type: i32,
    pub hot_bar_slot: i32,
    pub held_item: ItemInstance,
    pub head_position: Vec3,
    pub hand: u8,
}

impl Wire for ReleaseItemTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action_type)?;
        io.var_i32(&mut self.hot_bar_slot)?;
        self.held_item.marshal(io)?;
        io.vec3(&mut self.head_position)?;
        io.u8(&mut self.hand)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegacySetItemSlot {
    pub container_id: u8,
    pub slots: Vec<u8>,
}

impl Wire for LegacySetItemSlot {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.container_id)?;
        io.byte_slice(&mut self.slots)?;
        Ok(())
    }
}

impl Wire for UseItemTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        {
            let mut x = self.action_type as _;
            io.var_i32(&mut x)?;
            self.action_type = x as _;
        }
        {
            let mut x = self.trigger_type as _;
            io.u8(&mut x)?;
            self.trigger_type = x as _;
        }
        io.block_pos(&mut self.block_position)?;
        {
            let mut x = self.block_face as _;
            io.u8(&mut x)?;
            self.block_face = x as _;
        }
        io.var_i32(&mut self.hot_bar_slot)?;
        io.u8(&mut self.hand)?;
        self.held_item.marshal(io)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.clicked_position)?;
        io.var_u32(&mut self.block_runtime_id)?;
        io.u8(&mut self.client_prediction)?;
        io.u8(&mut self.client_cooldown_state)?;
        Ok(())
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
