use crate::protocol::*;

pub mod constants {
    pub const PLAYER_VIDEO_CAPTURE_ACTION_START: i32 = 0;
    pub const PLAYER_VIDEO_CAPTURE_ACTION_STOP: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerVideoCapture {
    pub action: u32,
    pub frame_rate: i32,
    pub file_prefix: String,
}

impl Packet for PlayerVideoCapture {
    const ID: u32 = 324;
}

impl Wire for PlayerVideoCapture {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        for _ in 0..2 {
            io.var_u32(&mut self.action)?;
            if self.action == 0 {
                io.i32(&mut self.frame_rate)?;
                io.string(&mut self.file_prefix)?;
            }
        }
        Ok(())
    }
}
