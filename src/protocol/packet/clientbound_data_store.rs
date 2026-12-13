use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataStore {
    pub updates: Vec<DataStoreChangeEntry>,
}

impl Packet for ClientBoundDataStore {
    const ID: u32 = 330;
}

impl Wire for ClientBoundDataStore {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.updates, Wire::marshal)?;
        Ok(())
    }
}
