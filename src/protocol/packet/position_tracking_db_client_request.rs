use crate::protocol::*;

pub mod constants {
    pub const POSITION_TRACKING_DB_REQUEST_ACTION_QUERY: i32 = 0;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionTrackingDBClientRequest {
    pub request_action: u8,
    pub tracking_id: i32,
}

impl Packet for PositionTrackingDBClientRequest {
    const ID: u32 = 154;
}

impl Wire for PositionTrackingDBClientRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.request_action)?;
        io.var_i32(&mut self.tracking_id)?;
        Ok(())
    }
}
