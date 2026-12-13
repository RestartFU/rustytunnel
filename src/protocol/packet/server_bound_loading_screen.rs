use crate::protocol::*;

pub mod constants {
    pub const LOADING_SCREEN_TYPE_UNKNOWN: i32 = 0;
    pub const LOADING_SCREEN_TYPE_START: i32 = 1;
    pub const LOADING_SCREEN_TYPE_END: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundLoadingScreen {
    pub kind: i32,
    pub loading_screen_id: Option<u32>,
}

impl Packet for ServerBoundLoadingScreen {
    const ID: u32 = 312;
}

impl Wire for ServerBoundLoadingScreen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.kind)?;
        io.optional(&mut self.loading_screen_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
