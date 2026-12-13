use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyDestinationCookieResponse {
    pub cookie: String,
    pub accepted: bool,
}

impl Packet for PartyDestinationCookieResponse {
    const ID: u32 = 350;
}

impl Wire for PartyDestinationCookieResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.cookie)?;
        io.bool(&mut self.accepted)?;
        Ok(())
    }
}
