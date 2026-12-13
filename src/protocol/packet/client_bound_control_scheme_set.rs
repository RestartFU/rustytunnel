use crate::protocol::*;

pub mod constants {
    pub const CONTROL_SCHEME_LOCKED_PLAYER_RELATIVE_STRAFE: i32 = 0;
    pub const CONTROL_SCHEME_CAMERA_RELATIVE: i32 = 1;
    pub const CONTROL_SCHEME_CAMERA_RELATIVE_STRAFE: i32 = 2;
    pub const CONTROL_SCHEME_PLAYER_RELATIVE: i32 = 3;
    pub const CONTROL_SCHEME_PLAYER_RELATIVE_STRAFE: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundControlSchemeSet {
    pub control_scheme: u8,
}

impl Packet for ClientBoundControlSchemeSet {
    const ID: u32 = 327;
}

impl Wire for ClientBoundControlSchemeSet {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.control_scheme)?;
        Ok(())
    }
}
