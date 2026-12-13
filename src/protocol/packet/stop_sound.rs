use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StopSound {
    pub sound_name: String,
    pub stop_all: bool,
    pub stop_music_legacy: bool,
}

impl Packet for StopSound {
    const ID: u32 = 87;
}

impl Wire for StopSound {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.sound_name)?;
        io.bool(&mut self.stop_all)?;
        io.bool(&mut self.stop_music_legacy)?;
        Ok(())
    }
}
