use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventoryContent {
    pub window_id: u32,
    pub content: Vec<ItemInstance>,
    pub container: FullContainerName,
    pub storage_item: ItemInstance,
}

impl Packet for InventoryContent {
    const ID: u32 = 49;
}

impl Wire for InventoryContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.window_id)?;
        io.slice(&mut self.content, |v, io| v.marshal(io))?;
        self.container.marshal(io)?;
        self.storage_item.marshal(io)?;
        Ok(())
    }
}
