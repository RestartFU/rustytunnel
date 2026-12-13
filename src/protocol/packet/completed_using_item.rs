use crate::protocol::*;

pub mod constants {
    pub const USE_ITEM_EQUIP_ARMOUR: i32 = 0;
    pub const USE_ITEM_EAT: i32 = 1;
    pub const USE_ITEM_ATTACK: i32 = 2;
    pub const USE_ITEM_CONSUME: i32 = 3;
    pub const USE_ITEM_THROW: i32 = 4;
    pub const USE_ITEM_SHOOT: i32 = 5;
    pub const USE_ITEM_PLACE: i32 = 6;
    pub const USE_ITEM_FILL_BOTTLE: i32 = 7;
    pub const USE_ITEM_FILL_BUCKET: i32 = 8;
    pub const USE_ITEM_POUR_BUCKET: i32 = 9;
    pub const USE_ITEM_USE_TOOL: i32 = 10;
    pub const USE_ITEM_INTERACT: i32 = 11;
    pub const USE_ITEM_RETRIEVED: i32 = 12;
    pub const USE_ITEM_DYED: i32 = 13;
    pub const USE_ITEM_TRADED: i32 = 14;
    pub const USE_ITEM_BRUSHING_COMPLETED: i32 = 15;
    pub const USE_ITEM_OPENED_VAULT: i32 = 16;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompletedUsingItem {
    pub used_item_id: i16,
    pub use_method: i32,
}

impl Packet for CompletedUsingItem {
    const ID: u32 = 142;
}

impl Wire for CompletedUsingItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.used_item_id)?;
        io.i32(&mut self.use_method)?;
        Ok(())
    }
}
