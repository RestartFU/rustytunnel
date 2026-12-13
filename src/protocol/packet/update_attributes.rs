use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAttributes {
    pub entity_runtime_id: u64,
    pub attributes: Vec<Attribute>,
    pub tick: u64,
}

impl Packet for UpdateAttributes {
    const ID: u32 = 29;
}

impl Wire for UpdateAttributes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.slice(&mut self.attributes, Wire::marshal)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
