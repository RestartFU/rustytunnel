use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeItemActor {
    pub item_entity_runtime_id: u64,
    pub taker_entity_runtime_id: u64,
}

impl Packet for TakeItemActor {
    const ID: u32 = 17;
}

impl Wire for TakeItemActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.item_entity_runtime_id)?;
        io.var_u64(&mut self.taker_entity_runtime_id)?;
        Ok(())
    }
}
