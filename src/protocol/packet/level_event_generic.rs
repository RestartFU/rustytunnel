use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelEventGeneric {
    pub event_id: i32,
    pub serialised_event_data: Vec<u8>,
}

impl Packet for LevelEventGeneric {
    const ID: u32 = 124;
}

impl Wire for LevelEventGeneric {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.event_id)?;
        io.bytes(&mut self.serialised_event_data)?;
        Ok(())
    }
}
