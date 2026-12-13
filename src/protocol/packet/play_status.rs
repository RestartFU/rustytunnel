use crate::protocol::*;

pub mod constants {
    pub const PLAY_STATUS_LOGIN_SUCCESS: i32 = 0;
    pub const PLAY_STATUS_LOGIN_FAILED_CLIENT: i32 = 1;
    pub const PLAY_STATUS_LOGIN_FAILED_SERVER: i32 = 2;
    pub const PLAY_STATUS_PLAYER_SPAWN: i32 = 3;
    pub const PLAY_STATUS_LOGIN_FAILED_INVALID_TENANT: i32 = 4;
    pub const PLAY_STATUS_LOGIN_FAILED_VANILLA_EDU: i32 = 5;
    pub const PLAY_STATUS_LOGIN_FAILED_EDU_VANILLA: i32 = 6;
    pub const PLAY_STATUS_LOGIN_FAILED_SERVER_FULL: i32 = 7;
    pub const PLAY_STATUS_LOGIN_FAILED_EDITOR_VANILLA: i32 = 8;
    pub const PLAY_STATUS_LOGIN_FAILED_VANILLA_EDITOR: i32 = 9;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayStatus {
    pub status: i32,
}

impl Packet for PlayStatus {
    const ID: u32 = 2;
}

impl Wire for PlayStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.be_i32(&mut self.status)?;
        Ok(())
    }
}
