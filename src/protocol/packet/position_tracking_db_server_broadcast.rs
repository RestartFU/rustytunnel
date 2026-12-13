use crate::protocol::*;

pub mod constants {
    pub const POSITION_TRACKING_DB_BROADCAST_ACTION_UPDATE: i32 = 0;
    pub const POSITION_TRACKING_DB_BROADCAST_ACTION_DESTROY: i32 = 1;
    pub const POSITION_TRACKING_DB_BROADCAST_ACTION_NOT_FOUND: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionTrackingDBServerBroadcast {
    pub broadcast_action: u8,
    pub tracking_id: i32,
    pub payload: Compound,
}

impl Packet for PositionTrackingDBServerBroadcast {
    const ID: u32 = 153;
}

impl Wire for PositionTrackingDBServerBroadcast {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.broadcast_action)?;
        io.var_i32(&mut self.tracking_id)?;
        io.nbt(&mut self.payload)?;
        Ok(())
    }
}
