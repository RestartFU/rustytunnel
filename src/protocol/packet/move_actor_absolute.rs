use crate::protocol::*;

pub mod constants {
    pub const MOVE_FLAG_ON_GROUND: i32 = 1;
    pub const MOVE_FLAG_TELEPORT: i32 = 2;
    pub const MOVE_FLAG_FORCE_MOVE: i32 = 4;
    pub const MOVE_FLAG_FORCE_COMPLETION: i32 = 8;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoveActorAbsolute {
    pub entity_runtime_id: u64,
    pub flags: u8,
    pub position: Vec3,
    pub rotation: Vec3,
}

impl Packet for MoveActorAbsolute {
    const ID: u32 = 18;
}

impl Wire for MoveActorAbsolute {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.flags)?;
        io.vec3(&mut self.position)?;
        for angle in &mut self.rotation {
            io.angle(angle)?;
        }
        Ok(())
    }
}
