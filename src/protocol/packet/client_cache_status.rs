use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCacheStatus {
    pub enabled: bool,
}

impl Packet for ClientCacheStatus {
    const ID: u32 = 129;
}

impl Wire for ClientCacheStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
