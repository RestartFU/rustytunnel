use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobArmourEquipment {
    pub entity_runtime_id: u64,
    pub helmet: ItemInstance,
    pub chestplate: ItemInstance,
    pub leggings: ItemInstance,
    pub boots: ItemInstance,
    pub body: ItemInstance,
}

impl Packet for MobArmourEquipment {
    const ID: u32 = 32;
}

impl Wire for MobArmourEquipment {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        self.helmet.marshal(io)?;
        self.chestplate.marshal(io)?;
        self.leggings.marshal(io)?;
        self.boots.marshal(io)?;
        self.body.marshal(io)?;
        Ok(())
    }
}
