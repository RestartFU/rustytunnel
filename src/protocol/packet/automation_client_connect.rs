use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutomationClientConnect {
    pub server_uri: String,
}

impl Packet for AutomationClientConnect {
    const ID: u32 = 95;
}

impl Wire for AutomationClientConnect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.server_uri)?;
        Ok(())
    }
}
