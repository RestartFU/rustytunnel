use crate::protocol::*;

pub mod constants {
    pub const FURNACE_LAYOUT_NONE: i32 = 0;
    pub const FURNACE_LAYOUT_INVENTORY_ONLY: i32 = 1;
    pub const FURNACE_LAYOUT_DEFAULT: i32 = 2;
    pub const FURNACE_LEFT_TAB_NONE: i32 = 0;
    pub const FURNACE_LEFT_TAB_RECIPE_FOOD: i32 = 1;
    pub const FURNACE_LEFT_TAB_RECIPE_ITEMS: i32 = 2;
    pub const FURNACE_LEFT_TAB_RECIPE_BLOCKS: i32 = 3;
    pub const FURNACE_LEFT_TAB_RECIPE_SEARCH: i32 = 4;
    pub const FURNACE_LEFT_TAB_INVENTORY: i32 = 5;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FurnaceOptions {
    pub left_furnace_tab: i32,
    pub filtering: bool,
    pub layout: i32,
}

impl Wire for FurnaceOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.left_furnace_tab)?;
        io.bool(&mut self.filtering)?;
        io.var_i32(&mut self.layout)?;
        Ok(())
    }
}
