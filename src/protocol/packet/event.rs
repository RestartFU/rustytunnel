use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    pub entity_runtime_id: i64,
    pub use_player_id: bool,
    pub event: EventData,
}

impl Packet for Event {
    const ID: u32 = 65;
}

impl Wire for Event {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_runtime_id)?;
        io.event_type(&mut self.event)?;
        io.bool(&mut self.use_player_id)?;
        io.event_ordinal(&mut self.event)?;
        self.event.marshal(io)?;
        Ok(())
    }
}
