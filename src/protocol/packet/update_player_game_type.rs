use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdatePlayerGameType {
    pub game_type: i32,
    pub player_unique_id: i64,
    pub tick: u64,
}

impl Packet for UpdatePlayerGameType {
    const ID: u32 = 151;
}

impl Wire for UpdatePlayerGameType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.game_type)?;
        io.var_i64(&mut self.player_unique_id)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
