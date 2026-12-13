use crate::protocol::*;

pub mod constants {
    pub const SOUND_DATA_UPDATE_STOP: i32 = 0;
    pub const SOUND_DATA_UPDATE_SET_VOLUME: i32 = 1;
    pub const SOUND_DATA_UPDATE_SET_PITCH: i32 = 2;
    pub const SOUND_DATA_UPDATE_FADE: i32 = 3;
    pub const SOUND_DATA_UPDATE_SEEK_TO: i32 = 4;
    pub const SOUND_DATA_UPDATE_PAUSE: i32 = 5;
    pub const SOUND_DATA_UPDATE_RESUME: i32 = 6;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundDataUpdate {
    pub kind: u8,
    pub volume: f32,
    pub pitch: f32,
    pub duration: f32,
    pub target_volume: f32,
    pub seconds: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundAttachOptions {
    pub entity_runtime_id: u64,
}

impl Wire for SoundAttachOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}

impl Wire for SoundDataUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut index = self.kind as u32;
        io.var_u32(&mut index)?;
        io.u8(&mut self.kind)?;
        match self.kind {
            0 | 5 | 6 => {}
            1 => {
                io.f32(&mut self.volume)?;
            }
            2 => {
                io.f32(&mut self.pitch)?;
            }
            3 => {
                io.f32(&mut self.duration)?;
                io.f32(&mut self.target_volume)?;
            }
            4 => {
                io.f32(&mut self.seconds)?;
            }
            _ => bail!("invalid SoundDataUpdate variant"),
        }
        Ok(())
    }
}
