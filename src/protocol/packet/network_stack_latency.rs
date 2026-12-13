use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkStackLatency {
    pub timestamp: i64,
    pub needs_response: bool,
}

impl Packet for NetworkStackLatency {
    const ID: u32 = 115;
}

impl Wire for NetworkStackLatency {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.timestamp)?;
        io.bool(&mut self.needs_response)?;
        Ok(())
    }
}
