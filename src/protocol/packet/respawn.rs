use crate::protocol::*;

pub mod constants {
    pub const RESPAWN_STATE_SEARCHING_FOR_SPAWN: i32 = 0;
    pub const RESPAWN_STATE_READY_TO_SPAWN: i32 = 1;
    pub const RESPAWN_STATE_CLIENT_READY_TO_SPAWN: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Respawn {
    pub position: Vec3,
    pub state: u8,
    pub entity_runtime_id: u64,
}

impl Packet for Respawn {
    const ID: u32 = 45;
}

impl Wire for Respawn {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        io.u8(&mut self.state)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
