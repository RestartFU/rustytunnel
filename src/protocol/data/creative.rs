use crate::protocol::*;

pub mod constants {
    pub const CREATIVE_CATEGORY_ALL: i32 = 0;
    pub const CREATIVE_CATEGORY_CONSTRUCTION: i32 = 1;
    pub const CREATIVE_CATEGORY_NATURE: i32 = 2;
    pub const CREATIVE_CATEGORY_EQUIPMENT: i32 = 3;
    pub const CREATIVE_CATEGORY_ITEMS: i32 = 4;
    pub const CREATIVE_CATEGORY_ITEM_COMMAND_ONLY: i32 = 5;
    pub const CREATIVE_CATEGORY_UNDEFINED: i32 = 6;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreativeGroup {
    pub category: u8,
    pub name: String,
    pub icon: ItemStack,
}

impl Wire for CreativeGroup {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.category)?;
        io.string(&mut self.name)?;
        self.icon.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreativeItem {
    pub creative_item_network_id: u32,
    pub item: ItemStack,
    pub group_index: u32,
}

impl Wire for CreativeItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.creative_item_network_id)?;
        self.item.marshal(io)?;
        io.var_u32(&mut self.group_index)?;
        Ok(())
    }
}
