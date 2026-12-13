use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerHotBar {
    pub selected_hot_bar_slot: u32,
    pub window_id: u8,
    pub select_hot_bar_slot: bool,
}

impl Packet for PlayerHotBar {
    const ID: u32 = 48;
}

impl Wire for PlayerHotBar {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.selected_hot_bar_slot)?;
        io.u8(&mut self.window_id)?;
        io.bool(&mut self.select_hot_bar_slot)?;
        Ok(())
    }
}
