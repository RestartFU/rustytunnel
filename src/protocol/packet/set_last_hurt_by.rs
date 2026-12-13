use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetLastHurtBy {
    pub entity_type: i32,
}

impl Packet for SetLastHurtBy {
    const ID: u32 = 96;
}

impl Wire for SetLastHurtBy {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.entity_type)?;
        Ok(())
    }
}
