use crate::protocol::*;

pub mod constants {
    pub const SHOW_CREDITS_STATUS_START: i32 = 0;
    pub const SHOW_CREDITS_STATUS_END: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowCredits {
    pub player_runtime_id: u64,
    pub status_type: i32,
}

impl Packet for ShowCredits {
    const ID: u32 = 75;
}

impl Wire for ShowCredits {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.player_runtime_id)?;
        io.var_i32(&mut self.status_type)?;
        Ok(())
    }
}
