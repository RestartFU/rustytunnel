use crate::protocol::*;

pub mod constants {
    pub const CONTAINER_ANVIL_INPUT: i32 = 0;
    pub const CONTAINER_ANVIL_MATERIAL: i32 = 1;
    pub const CONTAINER_ANVIL_RESULT_PREVIEW: i32 = 2;
    pub const CONTAINER_SMITHING_TABLE_INPUT: i32 = 3;
    pub const CONTAINER_SMITHING_TABLE_MATERIAL: i32 = 4;
    pub const CONTAINER_SMITHING_TABLE_RESULT_PREVIEW: i32 = 5;
    pub const CONTAINER_ARMOR: i32 = 6;
    pub const CONTAINER_LEVEL_ENTITY: i32 = 7;
    pub const CONTAINER_BEACON_PAYMENT: i32 = 8;
    pub const CONTAINER_BREWING_STAND_INPUT: i32 = 9;
    pub const CONTAINER_BREWING_STAND_RESULT: i32 = 10;
    pub const CONTAINER_BREWING_STAND_FUEL: i32 = 11;
    pub const CONTAINER_COMBINED_HOT_BAR_AND_INVENTORY: i32 = 12;
    pub const CONTAINER_CRAFTING_INPUT: i32 = 13;
    pub const CONTAINER_CRAFTING_OUTPUT_PREVIEW: i32 = 14;
    pub const CONTAINER_RECIPE_CONSTRUCTION: i32 = 15;
    pub const CONTAINER_RECIPE_NATURE: i32 = 16;
    pub const CONTAINER_RECIPE_ITEMS: i32 = 17;
    pub const CONTAINER_RECIPE_SEARCH: i32 = 18;
    pub const CONTAINER_RECIPE_SEARCH_BAR: i32 = 19;
    pub const CONTAINER_RECIPE_EQUIPMENT: i32 = 20;
    pub const CONTAINER_RECIPE_BOOK: i32 = 21;
    pub const CONTAINER_ENCHANTING_INPUT: i32 = 22;
    pub const CONTAINER_ENCHANTING_MATERIAL: i32 = 23;
    pub const CONTAINER_FURNACE_FUEL: i32 = 24;
    pub const CONTAINER_FURNACE_INGREDIENT: i32 = 25;
    pub const CONTAINER_FURNACE_RESULT: i32 = 26;
    pub const CONTAINER_HORSE_EQUIP: i32 = 27;
    pub const CONTAINER_HOT_BAR: i32 = 28;
    pub const CONTAINER_INVENTORY: i32 = 29;
    pub const CONTAINER_SHULKER_BOX: i32 = 30;
    pub const CONTAINER_TRADE_INGREDIENT_ONE: i32 = 31;
    pub const CONTAINER_TRADE_INGREDIENT_TWO: i32 = 32;
    pub const CONTAINER_TRADE_RESULT_PREVIEW: i32 = 33;
    pub const CONTAINER_OFFHAND: i32 = 34;
    pub const CONTAINER_COMPOUND_CREATOR_INPUT: i32 = 35;
    pub const CONTAINER_COMPOUND_CREATOR_OUTPUT_PREVIEW: i32 = 36;
    pub const CONTAINER_ELEMENT_CONSTRUCTOR_OUTPUT_PREVIEW: i32 = 37;
    pub const CONTAINER_MATERIAL_REDUCER_INPUT: i32 = 38;
    pub const CONTAINER_MATERIAL_REDUCER_OUTPUT: i32 = 39;
    pub const CONTAINER_LAB_TABLE_INPUT: i32 = 40;
    pub const CONTAINER_LOOM_INPUT: i32 = 41;
    pub const CONTAINER_LOOM_DYE: i32 = 42;
    pub const CONTAINER_LOOM_MATERIAL: i32 = 43;
    pub const CONTAINER_LOOM_RESULT_PREVIEW: i32 = 44;
    pub const CONTAINER_BLAST_FURNACE_INGREDIENT: i32 = 45;
    pub const CONTAINER_SMOKER_INGREDIENT: i32 = 46;
    pub const CONTAINER_TRADE_TWO_INGREDIENT_ONE: i32 = 47;
    pub const CONTAINER_TRADE_TWO_INGREDIENT_TWO: i32 = 48;
    pub const CONTAINER_TRADE_TWO_RESULT_PREVIEW: i32 = 49;
    pub const CONTAINER_GRINDSTONE_INPUT: i32 = 50;
    pub const CONTAINER_GRINDSTONE_ADDITIONAL: i32 = 51;
    pub const CONTAINER_GRINDSTONE_RESULT_PREVIEW: i32 = 52;
    pub const CONTAINER_STONECUTTER_INPUT: i32 = 53;
    pub const CONTAINER_STONECUTTER_RESULT_PREVIEW: i32 = 54;
    pub const CONTAINER_CARTOGRAPHY_INPUT: i32 = 55;
    pub const CONTAINER_CARTOGRAPHY_ADDITIONAL: i32 = 56;
    pub const CONTAINER_CARTOGRAPHY_RESULT_PREVIEW: i32 = 57;
    pub const CONTAINER_BARREL: i32 = 58;
    pub const CONTAINER_CURSOR: i32 = 59;
    pub const CONTAINER_CREATED_OUTPUT: i32 = 60;
    pub const CONTAINER_SMITHING_TABLE_TEMPLATE: i32 = 61;
    pub const CONTAINER_CRAFTER_LEVEL_ENTITY: i32 = 62;
    pub const CONTAINER_DYNAMIC: i32 = 63;
    pub const CONTAINER_RECIPE_FOOD: i32 = 64;
    pub const CONTAINER_RECIPE_BLOCKS: i32 = 65;
    pub const CONTAINER_RECIPE_FURNACE_ITEMS: i32 = 66;
    pub const CONTAINER_DISC_PRESS_BLOCK: i32 = 67;
    pub const CONTAINER_DISC_PRESS_DYE: i32 = 68;
    pub const CONTAINER_DISC_PRESS_DISC: i32 = 69;
    pub const CONTAINER_DISC_PRESS_RESULT_PREVIEW: i32 = 70;
    pub const CONTAINER_VIRTUAL_CONTAINER: i32 = 71;
    pub const CONTAINER_TYPE_INVENTORY: i32 = -1;
    pub const CONTAINER_TYPE_CONTAINER: i32 = 0;
    pub const CONTAINER_TYPE_WORKBENCH: i32 = 1;
    pub const CONTAINER_TYPE_FURNACE: i32 = 2;
    pub const CONTAINER_TYPE_ENCHANTMENT: i32 = 3;
    pub const CONTAINER_TYPE_BREWING_STAND: i32 = 4;
    pub const CONTAINER_TYPE_ANVIL: i32 = 5;
    pub const CONTAINER_TYPE_DISPENSER: i32 = 6;
    pub const CONTAINER_TYPE_DROPPER: i32 = 7;
    pub const CONTAINER_TYPE_HOPPER: i32 = 8;
    pub const CONTAINER_TYPE_CAULDRON: i32 = 9;
    pub const CONTAINER_TYPE_CART_CHEST: i32 = 10;
    pub const CONTAINER_TYPE_CART_HOPPER: i32 = 11;
    pub const CONTAINER_TYPE_HORSE: i32 = 12;
    pub const CONTAINER_TYPE_BEACON: i32 = 13;
    pub const CONTAINER_TYPE_STRUCTURE_EDITOR: i32 = 14;
    pub const CONTAINER_TYPE_TRADE: i32 = 15;
    pub const CONTAINER_TYPE_COMMAND_BLOCK: i32 = 16;
    pub const CONTAINER_TYPE_JUKEBOX: i32 = 17;
    pub const CONTAINER_TYPE_ARMOUR: i32 = 18;
    pub const CONTAINER_TYPE_HAND: i32 = 19;
    pub const CONTAINER_TYPE_COMPOUND_CREATOR: i32 = 20;
    pub const CONTAINER_TYPE_ELEMENT_CONSTRUCTOR: i32 = 21;
    pub const CONTAINER_TYPE_MATERIAL_REDUCER: i32 = 22;
    pub const CONTAINER_TYPE_LAB_TABLE: i32 = 23;
    pub const CONTAINER_TYPE_LOOM: i32 = 24;
    pub const CONTAINER_TYPE_LECTERN: i32 = 25;
    pub const CONTAINER_TYPE_GRINDSTONE: i32 = 26;
    pub const CONTAINER_TYPE_BLAST_FURNACE: i32 = 27;
    pub const CONTAINER_TYPE_SMOKER: i32 = 28;
    pub const CONTAINER_TYPE_STONECUTTER: i32 = 29;
    pub const CONTAINER_TYPE_CARTOGRAPHY: i32 = 30;
    pub const CONTAINER_TYPE_HUD: i32 = 31;
    pub const CONTAINER_TYPE_JIGSAW_EDITOR: i32 = 32;
    pub const CONTAINER_TYPE_SMITHING_TABLE: i32 = 33;
    pub const CONTAINER_TYPE_CHEST_BOAT: i32 = 34;
    pub const CONTAINER_TYPE_DECORATED_POT: i32 = 35;
    pub const CONTAINER_TYPE_CRAFTER: i32 = 36;
    pub const CONTAINER_TYPE_DISC_PRESS: i32 = 38;
    pub const CONTAINER_TYPE_VIRTUAL_CONTAINER: i32 = 39;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FullContainerName {
    pub container_id: u8,
    pub dynamic_container_id: Option<u32>,
}

impl Wire for FullContainerName {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.container_id)?;
        io.optional(&mut self.dynamic_container_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
