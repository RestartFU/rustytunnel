use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnchantmentOption {
    pub cost: u8,
    pub enchantments: ItemEnchantments,
    pub name: String,
    pub recipe_network_id: u32,
}

impl Wire for EnchantmentOption {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.cost)?;
        self.enchantments.marshal(io)?;
        io.string(&mut self.name)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemEnchantments {
    pub slot: i32,
    pub enchantments: [Vec<EnchantmentInstance>; 3],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnchantmentInstance {
    pub kind: u8,
    pub level: u8,
}

impl Wire for EnchantmentInstance {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.kind)?;
        io.u8(&mut self.level)?;
        Ok(())
    }
}

impl Wire for ItemEnchantments {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.slot)?;
        for items in &mut self.enchantments {
            io.slice(items, Wire::marshal)?;
        }
        Ok(())
    }
}
