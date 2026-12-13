use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerToggleArmorVisibilityRequest {
    pub hide_armor: bool,
}

impl Packet for PlayerToggleArmorVisibilityRequest {
    const ID: u32 = 364;
}

impl Wire for PlayerToggleArmorVisibilityRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.hide_armor)?;
        Ok(())
    }
}
