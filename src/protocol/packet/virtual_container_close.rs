use crate::protocol::*;

pub mod constants {
    pub const VIRTUAL_CONTAINER_CLOSE_KIND_REQUEST: i32 = 0;
    pub const VIRTUAL_CONTAINER_CLOSE_KIND_CLOSED: i32 = 1;
    pub const VIRTUAL_CONTAINER_CLOSE_KIND_CONFIRMED: i32 = 2;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_UNKNOWN: i32 = 0;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_USER_CLOSED: i32 = 1;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_SERVER_REQUESTED: i32 = 2;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_USER_BUSY: i32 = 3;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_CLIENT_NOT_READY: i32 = 4;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_INVALID_CONTENTS: i32 = 5;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_UI_CREATION_FAILED: i32 = 6;
    pub const VIRTUAL_CONTAINER_CLOSE_CAUSE_UI_CANCELLED: i32 = 7;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VirtualContainerClose {
    pub session_id: u64,
    pub kind: u8,
    pub cause: u8,
}

impl Packet for VirtualContainerClose {
    const ID: u32 = 367;
}

impl Wire for VirtualContainerClose {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.session_id)?;
        io.u8(&mut self.kind)?;
        io.u8(&mut self.cause)?;
        Ok(())
    }
}
