use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GUIDataPickItem {
    pub item_name: String,
    pub item_effects: String,
    pub hot_bar_slot: i32,
}

impl Packet for GUIDataPickItem {
    const ID: u32 = 54;
}

impl Wire for GUIDataPickItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.item_name)?;
        io.string(&mut self.item_effects)?;
        io.i32(&mut self.hot_bar_slot)?;
        Ok(())
    }
}
