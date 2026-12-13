use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundRequestOnlineMusicPlayback {
    pub request_id: u32,
    pub sound_event_name: String,
}

impl Packet for ServerboundRequestOnlineMusicPlayback {
    const ID: u32 = 362;
}

impl Wire for ServerboundRequestOnlineMusicPlayback {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.request_id)?;
        io.string(&mut self.sound_event_name)?;
        Ok(())
    }
}
