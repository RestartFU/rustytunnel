use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimData {
    pub patterns: Vec<TrimPattern>,
    pub materials: Vec<TrimMaterial>,
}

impl Packet for TrimData {
    const ID: u32 = 302;
}

impl Wire for TrimData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.patterns, Wire::marshal)?;
        io.slice(&mut self.materials, Wire::marshal)?;
        Ok(())
    }
}
