use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhotoInfoRequest {
    pub photo_id: i64,
}

impl Packet for PhotoInfoRequest {
    const ID: u32 = 173;
}

impl Wire for PhotoInfoRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.photo_id)?;
        Ok(())
    }
}
