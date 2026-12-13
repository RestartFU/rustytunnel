use crate::protocol::*;

pub mod constants {
    pub const GAME_TYPE_SURVIVAL: i32 = 0;
    pub const GAME_TYPE_CREATIVE: i32 = 1;
    pub const GAME_TYPE_ADVENTURE: i32 = 2;
    pub const GAME_TYPE_DEFAULT: i32 = 5;
    pub const GAME_TYPE_SPECTATOR: i32 = 6;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPlayerGameType {
    pub game_type: i32,
}

impl Packet for SetPlayerGameType {
    const ID: u32 = 62;
}

impl Wire for SetPlayerGameType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.game_type)?;
        Ok(())
    }
}
