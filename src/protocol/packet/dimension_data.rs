use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DimensionData {
    pub definitions: Vec<DimensionDefinition>,
}

impl Packet for DimensionData {
    const ID: u32 = 180;
}

impl Wire for DimensionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.definitions, Wire::marshal)?;
        Ok(())
    }
}
