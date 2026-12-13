use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundUpdateSoundData {
    pub server_sound_handle: u64,
    pub update: SoundDataUpdate,
}

impl Packet for ClientboundUpdateSoundData {
    const ID: u32 = 348;
}

impl Wire for ClientboundUpdateSoundData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u64(&mut self.server_sound_handle)?;
        self.update.marshal(io)?;
        Ok(())
    }
}
