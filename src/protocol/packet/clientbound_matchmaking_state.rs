use crate::protocol::*;

pub mod constants {
    pub const MATCHMAKING_STATE_IDLE: i32 = 0;
    pub const MATCHMAKING_STATE_MATCHMAKING: i32 = 1;
    pub const MATCHMAKING_STATE_MATCH_FOUND: i32 = 2;
    pub const MATCHMAKING_STATE_CANCELED: i32 = 3;
    pub const MATCHMAKING_STATE_PLAYER_LEFT_PARTY: i32 = 4;
    pub const MATCHMAKING_STATE_PLAYER_LEFT_SERVER: i32 = 5;
    pub const MATCHMAKING_STATE_SERVER_SHUTDOWN: i32 = 6;
    pub const MATCHMAKING_STATE_TIMED_OUT: i32 = 7;
    pub const MATCHMAKING_STATE_REQUEUE_AS_PARTY: i32 = 8;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundMatchmakingState {
    pub state: u8,
    pub destination_name: String,
    pub options: Option<MatchmakingStateOptions>,
}

impl Packet for ClientboundMatchmakingState {
    const ID: u32 = 353;
}

impl Wire for ClientboundMatchmakingState {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.state)?;
        io.string(&mut self.destination_name)?;
        io.optional(&mut self.options, Wire::marshal)?;
        Ok(())
    }
}
