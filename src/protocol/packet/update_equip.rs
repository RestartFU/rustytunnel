use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateEquip {
    pub window_id: u8,
    pub window_type: u8,
    pub size: i32,
    pub entity_unique_id: i64,
    pub serialised_inventory_data: Vec<u8>,
}

impl Packet for UpdateEquip {
    const ID: u32 = 81;
}

impl Wire for UpdateEquip {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.window_type)?;
        io.var_i32(&mut self.size)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.bytes(&mut self.serialised_inventory_data)?;
        Ok(())
    }
}
