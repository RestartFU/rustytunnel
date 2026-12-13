use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackResponse {
    pub responses: Vec<ItemStackResponseData>,
}

impl Packet for ItemStackResponse {
    const ID: u32 = 148;
}

impl Wire for ItemStackResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.responses, Wire::marshal)?;
        Ok(())
    }
}
