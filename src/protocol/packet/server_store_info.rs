use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerStoreInfo {
    pub store_info: Option<StoreEntryPointInfo>,
}

impl Packet for ServerStoreInfo {
    const ID: u32 = 346;
}

impl Wire for ServerStoreInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.store_info, Wire::marshal)?;
        Ok(())
    }
}
