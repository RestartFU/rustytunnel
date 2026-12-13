use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventorySlot {
    pub window_id: u32,
    pub slot: u32,
    pub container: Option<FullContainerName>,
    pub storage_item: Option<ItemInstance>,
    pub new_item: ItemInstance,
}

impl Packet for InventorySlot {
    const ID: u32 = 50;
}

impl Wire for InventorySlot {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.window_id)?;
        io.var_u32(&mut self.slot)?;
        io.optional(&mut self.container, Wire::marshal)?;
        io.optional(&mut self.storage_item, |v, io| v.marshal(io))?;
        self.new_item.marshal(io)?;
        Ok(())
    }
}
