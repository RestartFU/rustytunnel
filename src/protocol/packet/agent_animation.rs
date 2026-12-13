use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentAnimation {
    pub animation: u8,
    pub entity_runtime_id: u64,
}

impl Packet for AgentAnimation {
    const ID: u32 = 304;
}

impl Wire for AgentAnimation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.animation)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
