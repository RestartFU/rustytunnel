use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetLocalPlayerAsInitialised {
    pub entity_runtime_id: u64,
}

impl Packet for SetLocalPlayerAsInitialised {
    const ID: u32 = 113;
}

impl Wire for SetLocalPlayerAsInitialised {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
