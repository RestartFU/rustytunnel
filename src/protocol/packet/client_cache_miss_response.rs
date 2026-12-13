use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCacheMissResponse {
    pub blobs: Vec<CacheBlob>,
}

impl Packet for ClientCacheMissResponse {
    const ID: u32 = 136;
}

impl Wire for ClientCacheMissResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.blobs, Wire::marshal)?;
        Ok(())
    }
}
