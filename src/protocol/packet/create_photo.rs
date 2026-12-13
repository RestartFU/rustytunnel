use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatePhoto {
    pub entity_unique_id: i64,
    pub photo_name: String,
    pub item_name: String,
}

impl Packet for CreatePhoto {
    const ID: u32 = 171;
}

impl Wire for CreatePhoto {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.string(&mut self.photo_name)?;
        io.string(&mut self.item_name)?;
        Ok(())
    }
}
