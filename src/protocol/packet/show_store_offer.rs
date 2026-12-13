use crate::protocol::*;

pub mod constants {
    pub const STORE_OFFER_TYPE_MARKETPLACE: i32 = 0;
    pub const STORE_OFFER_TYPE_DRESSING_ROOM: i32 = 1;
    pub const STORE_OFFER_TYPE_SERVER_PAGE: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowStoreOffer {
    pub offer_id: Uuid,
    pub kind: u8,
}

impl Packet for ShowStoreOffer {
    const ID: u32 = 91;
}

impl Wire for ShowStoreOffer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.offer_id)?;
        io.u8(&mut self.kind)?;
        Ok(())
    }
}
