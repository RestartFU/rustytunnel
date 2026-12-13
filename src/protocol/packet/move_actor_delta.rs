use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoveActorDelta {
    pub entity_runtime_id: u64,
    pub position_x: Option<f32>,
    pub position_y: Option<f32>,
    pub position_z: Option<f32>,
    pub rotation_x: Option<f32>,
    pub rotation_y: Option<f32>,
    pub rotation_y_head: Option<f32>,
    pub on_ground: bool,
    pub force_move: bool,
    pub force_move_local_entity: bool,
    pub force_completion: bool,
    pub ticks: u64,
}

impl Packet for MoveActorDelta {
    const ID: u32 = 111;
}

impl Wire for MoveActorDelta {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.optional(&mut self.position_x, |v, io| io.f32(v))?;
        io.optional(&mut self.position_y, |v, io| io.f32(v))?;
        io.optional(&mut self.position_z, |v, io| io.f32(v))?;
        io.optional(&mut self.rotation_x, |v, io| io.angle(v))?;
        io.optional(&mut self.rotation_y, |v, io| io.angle(v))?;
        io.optional(&mut self.rotation_y_head, |v, io| io.angle(v))?;
        io.bool(&mut self.on_ground)?;
        io.bool(&mut self.force_move)?;
        io.bool(&mut self.force_move_local_entity)?;
        io.bool(&mut self.force_completion)?;
        io.var_u64(&mut self.ticks)?;
        Ok(())
    }
}
