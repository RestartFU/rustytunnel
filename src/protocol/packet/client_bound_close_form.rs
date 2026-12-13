use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundCloseForm {}

impl Packet for ClientBoundCloseForm {
    const ID: u32 = 310;
}

impl Wire for ClientBoundCloseForm {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
