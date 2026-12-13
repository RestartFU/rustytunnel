use crate::protocol::*;

pub mod constants {
    pub const INVENTORY_TRANSACTION_TYPE_NORMAL: i32 = 0;
    pub const INVENTORY_TRANSACTION_TYPE_MISMATCH: i32 = 1;
    pub const INVENTORY_TRANSACTION_TYPE_USE_ITEM: i32 = 2;
    pub const INVENTORY_TRANSACTION_TYPE_USE_ITEM_ON_ENTITY: i32 = 3;
    pub const INVENTORY_TRANSACTION_TYPE_RELEASE_ITEM: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventoryTransaction {
    pub legacy_request_id: i32,
    pub legacy_set_item_slots: Vec<LegacySetItemSlot>,
    pub actions: Vec<InventoryAction>,
    pub transaction_data: InventoryTransactionData,
}

impl Packet for InventoryTransaction {
    const ID: u32 = 30;
}

impl Wire for InventoryTransaction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.legacy_request_id)?;
        let mut legacy = self.legacy_request_id < -1 && self.legacy_request_id & 1 == 0;
        io.bool(&mut legacy)?;
        if legacy {
            io.slice(&mut self.legacy_set_item_slots, Wire::marshal)?;
        }
        self.transaction_data.tag(io)?;
        io.slice(&mut self.actions, Wire::marshal)?;
        self.transaction_data.marshal(io)?;
        Ok(())
    }
}
