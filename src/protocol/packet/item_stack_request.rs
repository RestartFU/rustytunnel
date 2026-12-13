use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackRequest {
    pub requests: Vec<ItemStackRequestData>,
}

impl Packet for ItemStackRequest {
    const ID: u32 = 147;
}

impl Wire for ItemStackRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.requests, Wire::marshal)?;
        Ok(())
    }
}
