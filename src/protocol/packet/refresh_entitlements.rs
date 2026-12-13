use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefreshEntitlements {}

impl Packet for RefreshEntitlements {
    const ID: u32 = 305;
}

impl Wire for RefreshEntitlements {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
