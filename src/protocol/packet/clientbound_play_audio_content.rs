use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundPlayAudioContent {
    pub shared_metadata: String,
    pub playback_content: String,
    pub playback_type: u8,
    pub sound: PlaySound,
}

impl Packet for ClientboundPlayAudioContent {
    const ID: u32 = 359;
}

impl Wire for ClientboundPlayAudioContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.shared_metadata)?;
        io.string(&mut self.playback_content)?;
        io.audio_content_playback_type(&mut self.playback_type)?;
        self.sound.marshal(io)?;
        Ok(())
    }
}
