use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptCustomEvent {
    pub event_name: String,
    pub event_data: Vec<u8>,
}

impl Packet for ScriptCustomEvent {
    const ID: u32 = 117;
}

impl Wire for ScriptCustomEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.event_name)?;
        io.byte_slice(&mut self.event_data)?;
        Ok(())
    }
}
