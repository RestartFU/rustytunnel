use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundDataStore {
    pub update: DataStoreUpdate,
}

impl Packet for ServerBoundDataStore {
    const ID: u32 = 332;
}

impl Wire for ServerBoundDataStore {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.update.marshal(io)?;
        Ok(())
    }
}
