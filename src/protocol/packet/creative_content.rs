use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreativeContent {
    pub groups: Vec<CreativeGroup>,
    pub items: Vec<CreativeItem>,
}

impl Packet for CreativeContent {
    const ID: u32 = 145;
}

impl Wire for CreativeContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.groups, Wire::marshal)?;
        io.slice(&mut self.items, Wire::marshal)?;
        Ok(())
    }
}
