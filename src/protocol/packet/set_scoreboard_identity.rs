use crate::protocol::*;

pub mod constants {
    pub const SCOREBOARD_IDENTITY_ACTION_REGISTER: i32 = 0;
    pub const SCOREBOARD_IDENTITY_ACTION_CLEAR: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetScoreboardIdentity {
    pub action_type: u8,
    pub entries: Vec<ScoreboardIdentityEntry>,
}

impl Packet for SetScoreboardIdentity {
    const ID: u32 = 112;
}

impl Wire for SetScoreboardIdentity {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        ensure!(self.action_type <= 1, "invalid SetScoreboardIdentity");
        io.slice(&mut self.entries, Wire::marshal)?;
        Ok(())
    }
}
