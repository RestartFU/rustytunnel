use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemRegistry {
    pub items: Vec<ItemEntry>,
}

impl Packet for ItemRegistry {
    const ID: u32 = 162;
}

impl Wire for ItemRegistry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.items, Wire::marshal)?;
        Ok(())
    }
}
