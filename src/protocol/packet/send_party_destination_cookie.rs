use crate::protocol::*;

pub mod constants {
    pub const PARTY_DESTINATION_COOKIE_INTENT_NOTIFY: &str = "Notify";
    pub const PARTY_DESTINATION_COOKIE_INTENT_OPT_IN: &str = "OptIn";
    pub const PARTY_DESTINATION_COOKIE_INTENT_OPT_OUT: &str = "OptOut";
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SendPartyDestinationCookie {
    pub cookie: String,
    pub intent: String,
    pub destination_name: String,
}

impl Packet for SendPartyDestinationCookie {
    const ID: u32 = 349;
}

impl Wire for SendPartyDestinationCookie {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.cookie)?;
        io.string(&mut self.intent)?;
        io.string(&mut self.destination_name)?;
        Ok(())
    }
}
