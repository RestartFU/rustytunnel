use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheBlob {
    pub hash: u64,
    pub payload: Vec<u8>,
}

impl Wire for CacheBlob {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u64(&mut self.hash)?;
        io.byte_slice(&mut self.payload)?;
        Ok(())
    }
}
