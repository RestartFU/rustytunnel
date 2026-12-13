use crate::protocol::*;

pub mod constants {
    pub const SIMPLE_EVENT_COMMANDS_ENABLED: i32 = 1;
    pub const SIMPLE_EVENT_COMMANDS_DISABLED: i32 = 2;
    pub const SIMPLE_EVENT_UNLOCK_WORLD_TEMPLATE_SETTINGS: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimpleEvent {
    pub event_type: u16,
}

impl Packet for SimpleEvent {
    const ID: u32 = 64;
}

impl Wire for SimpleEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u16(&mut self.event_type)?;
        Ok(())
    }
}
