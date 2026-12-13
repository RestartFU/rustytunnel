use crate::protocol::*;

pub mod constants {
    pub const CLIENT_INPUT_LOCK_CAMERA: i32 = 2;
    pub const CLIENT_INPUT_LOCK_MOVEMENT: i32 = 4;
    pub const CLIENT_INPUT_LOCK_LATERAL_MOVEMENT: i32 = 16;
    pub const CLIENT_INPUT_LOCK_SNEAK: i32 = 32;
    pub const CLIENT_INPUT_LOCK_JUMP: i32 = 64;
    pub const CLIENT_INPUT_LOCK_MOUNT: i32 = 128;
    pub const CLIENT_INPUT_LOCK_DISMOUNT: i32 = 256;
    pub const CLIENT_INPUT_LOCK_MOVE_FORWARD: i32 = 512;
    pub const CLIENT_INPUT_LOCK_MOVE_BACKWARD: i32 = 1024;
    pub const CLIENT_INPUT_LOCK_MOVE_LEFT: i32 = 2048;
    pub const CLIENT_INPUT_LOCK_MOVE_RIGHT: i32 = 4096;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateClientInputLocks {
    pub locks: u32,
}

impl Packet for UpdateClientInputLocks {
    const ID: u32 = 196;
}

impl Wire for UpdateClientInputLocks {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.locks)?;
        Ok(())
    }
}
