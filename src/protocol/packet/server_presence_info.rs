use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerPresenceInfo {
    pub presence_info: Option<PresenceInfo>,
}

impl Packet for ServerPresenceInfo {
    const ID: u32 = 347;
}

impl Wire for ServerPresenceInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.presence_info, Wire::marshal)?;
        Ok(())
    }
}
