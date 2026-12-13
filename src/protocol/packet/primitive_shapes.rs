use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrimitiveShapes {
    pub shapes: Vec<PrimitiveShape>,
}

impl Packet for PrimitiveShapes {
    const ID: u32 = 328;
}

impl Wire for PrimitiveShapes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.shapes, Wire::marshal)?;
        Ok(())
    }
}
