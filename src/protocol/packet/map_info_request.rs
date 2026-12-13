use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapInfoRequest {
    pub map_id: i64,
    pub client_pixels: Vec<PixelRequest>,
}

impl Packet for MapInfoRequest {
    const ID: u32 = 68;
}

impl Wire for MapInfoRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.map_id)?;
        io.slice_u32(&mut self.client_pixels, Wire::marshal)?;
        Ok(())
    }
}
