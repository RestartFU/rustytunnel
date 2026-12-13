use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundOnlineMusicPlaybackResponse {
    pub request_id: u32,
    pub state: u8,
    pub shared_metadata: String,
    pub playback_content: String,
}

impl Packet for ClientboundOnlineMusicPlaybackResponse {
    const ID: u32 = 363;
}

impl Wire for ClientboundOnlineMusicPlaybackResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.request_id)?;
        io.music_playback_state(&mut self.state)?;
        io.string(&mut self.shared_metadata)?;
        io.string(&mut self.playback_content)?;
        Ok(())
    }
}
