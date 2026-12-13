use crate::protocol::*;

pub mod constants {
    pub const MOVE_MODE_NORMAL: i32 = 0;
    pub const MOVE_MODE_RESET: i32 = 1;
    pub const MOVE_MODE_TELEPORT: i32 = 2;
    pub const MOVE_MODE_ROTATION: i32 = 3;
    pub const TELEPORT_CAUSE_UNKNOWN: i32 = 0;
    pub const TELEPORT_CAUSE_PROJECTILE: i32 = 1;
    pub const TELEPORT_CAUSE_CHORUS_FRUIT: i32 = 2;
    pub const TELEPORT_CAUSE_COMMAND: i32 = 3;
    pub const TELEPORT_CAUSE_BEHAVIOUR: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovePlayer {
    pub entity_runtime_id: u64,
    pub position: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub head_yaw: f32,
    pub mode: u8,
    pub on_ground: bool,
    pub ridden_entity_runtime_id: u64,
    pub teleport_data: Option<TeleportData>,
    pub tick: u64,
}

impl Packet for MovePlayer {
    const ID: u32 = 19;
}

impl Wire for MovePlayer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.position)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.f32(&mut self.head_yaw)?;
        io.u8(&mut self.mode)?;
        io.bool(&mut self.on_ground)?;
        io.var_u64(&mut self.ridden_entity_runtime_id)?;
        io.optional(&mut self.teleport_data, Wire::marshal)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
