use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerSettingsRequest {}

impl Packet for ServerSettingsRequest {
    const ID: u32 = 102;
}

impl Wire for ServerSettingsRequest {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
