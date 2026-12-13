use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePacksReadyForValidation {}

impl Packet for ResourcePacksReadyForValidation {
    const ID: u32 = 340;
}

impl Wire for ResourcePacksReadyForValidation {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
