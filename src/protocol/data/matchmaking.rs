use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatchmakingStateOptions {
    pub triggering_player_name: Option<String>,
    pub triggered_by_local_player: Option<bool>,
}

impl Wire for MatchmakingStateOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.triggering_player_name, |v, io| io.string(v))?;
        io.optional(&mut self.triggered_by_local_player, |v, io| io.bool(v))?;
        Ok(())
    }
}
