use crate::protocol::*;

pub mod constants {
    pub const INVENTORY_LAYOUT_NONE: i32 = 0;
    pub const INVENTORY_LAYOUT_INVENTORY_ONLY: i32 = 1;
    pub const INVENTORY_LAYOUT_DEFAULT: i32 = 2;
    pub const INVENTORY_LAYOUT_RECIPE_BOOK_ONLY: i32 = 3;
    pub const INVENTORY_LEFT_TAB_NONE: i32 = 0;
    pub const INVENTORY_LEFT_TAB_CONSTRUCTION: i32 = 1;
    pub const INVENTORY_LEFT_TAB_EQUIPMENT: i32 = 2;
    pub const INVENTORY_LEFT_TAB_ITEMS: i32 = 3;
    pub const INVENTORY_LEFT_TAB_NATURE: i32 = 4;
    pub const INVENTORY_LEFT_TAB_SEARCH: i32 = 5;
    pub const INVENTORY_LEFT_TAB_SURVIVAL: i32 = 6;
    pub const INVENTORY_RIGHT_TAB_NONE: i32 = 0;
    pub const INVENTORY_RIGHT_TAB_FULL_SCREEN: i32 = 1;
    pub const INVENTORY_RIGHT_TAB_CRAFTING: i32 = 2;
    pub const INVENTORY_RIGHT_TAB_ARMOUR: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPlayerInventoryOptions {
    pub left_inventory_tab: i32,
    pub right_inventory_tab: i32,
    pub filtering: bool,
    pub inventory_layout: i32,
    pub crafting_layout: i32,
}

impl Packet for SetPlayerInventoryOptions {
    const ID: u32 = 307;
}

impl Wire for SetPlayerInventoryOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.left_inventory_tab)?;
        io.var_i32(&mut self.right_inventory_tab)?;
        io.bool(&mut self.filtering)?;
        io.var_i32(&mut self.inventory_layout)?;
        io.var_i32(&mut self.crafting_layout)?;
        Ok(())
    }
}
