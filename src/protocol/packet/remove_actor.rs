use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoveActor {
    pub entity_unique_id: i64,
}

impl Packet for RemoveActor {
    const ID: u32 = 14;
}

impl Wire for RemoveActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        Ok(())
    }
}
