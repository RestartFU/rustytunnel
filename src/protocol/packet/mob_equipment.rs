use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobEquipment {
    pub entity_runtime_id: u64,
    pub new_item: ItemInstance,
    pub inventory_slot: u8,
    pub hot_bar_slot: u8,
    pub window_id: u8,
}

impl Packet for MobEquipment {
    const ID: u32 = 31;
}

impl Wire for MobEquipment {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        self.new_item.marshal(io)?;
        io.u8(&mut self.inventory_slot)?;
        io.u8(&mut self.hot_bar_slot)?;
        io.u8(&mut self.window_id)?;
        Ok(())
    }
}
