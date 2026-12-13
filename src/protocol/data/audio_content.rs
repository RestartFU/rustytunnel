use crate::protocol::*;

pub mod constants {
    pub const AUDIO_CONTENT_PLAYBACK_TYPE_MUSIC: i32 = 0;
    pub const AUDIO_CONTENT_PLAYBACK_TYPE_SOUND: i32 = 1;
    pub const AUDIO_CONTENT_PLAYBACK_TYPE_CONCURRENT_MUSIC: i32 = 2;
    pub const MUSIC_PLAYBACK_STATE_LOCAL: i32 = 0;
    pub const MUSIC_PLAYBACK_STATE_ONLINE: i32 = 1;
    pub const MUSIC_PLAYBACK_STATE_NOT_FOUND: i32 = 2;
    pub const MUSIC_PLAYBACK_STATE_PENDING: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioContentRegistrationEntry {
    pub audio_content_id: String,
    pub shared_metadata: String,
    pub server_content: String,
    pub playback_content: String,
}

impl Wire for AudioContentRegistrationEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.audio_content_id)?;
        io.string(&mut self.shared_metadata)?;
        io.string(&mut self.server_content)?;
        io.string(&mut self.playback_content)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MusicPlaybackFailureEntry {
    pub state: u8,
    pub description: String,
}

impl Wire for MusicPlaybackFailureEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.music_playback_state(&mut self.state)?;
        io.string(&mut self.description)?;
        Ok(())
    }
}
