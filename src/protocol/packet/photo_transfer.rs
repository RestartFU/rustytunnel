use crate::protocol::*;

pub mod constants {
    pub const PHOTO_TYPE_PORTFOLIO: i32 = 0;
    pub const PHOTO_TYPE_PHOTO_ITEM: i32 = 1;
    pub const PHOTO_TYPE_BOOK: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhotoTransfer {
    pub photo_name: String,
    pub photo_data: Vec<u8>,
    pub book_id: String,
    pub photo_type: u8,
    pub source_type: u8,
    pub owner_entity_unique_id: i64,
    pub new_photo_name: String,
}

impl Packet for PhotoTransfer {
    const ID: u32 = 99;
}

impl Wire for PhotoTransfer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.photo_name)?;
        io.byte_slice(&mut self.photo_data)?;
        io.string(&mut self.book_id)?;
        io.u8(&mut self.photo_type)?;
        io.u8(&mut self.source_type)?;
        io.i64(&mut self.owner_entity_unique_id)?;
        io.string(&mut self.new_photo_name)?;
        Ok(())
    }
}
