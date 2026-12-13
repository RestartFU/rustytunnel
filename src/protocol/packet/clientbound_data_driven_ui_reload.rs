use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataDrivenUIReload {}

impl Packet for ClientBoundDataDrivenUIReload {
    const ID: u32 = 335;
}

impl Wire for ClientBoundDataDrivenUIReload {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
