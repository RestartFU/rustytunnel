use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCacheBlobStatus {
    pub miss_hashes: Vec<u64>,
    pub hit_hashes: Vec<u64>,
}

impl Packet for ClientCacheBlobStatus {
    const ID: u32 = 135;
}

impl Wire for ClientCacheBlobStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.miss_hashes, |v, io| io.u64(v))?;
        io.slice(&mut self.hit_hashes, |v, io| io.u64(v))?;
        Ok(())
    }
}
