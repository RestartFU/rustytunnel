use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundMusicPlaybackFailure {
    pub failures: Vec<MusicPlaybackFailureEntry>,
}

impl Packet for ClientboundMusicPlaybackFailure {
    const ID: u32 = 365;
}

impl Wire for ClientboundMusicPlaybackFailure {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.failures, Wire::marshal)?;
        Ok(())
    }
}
