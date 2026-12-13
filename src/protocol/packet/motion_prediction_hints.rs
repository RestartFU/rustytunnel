use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionPredictionHints {
    pub entity_runtime_id: u64,
    pub velocity: Vec3,
    pub on_ground: bool,
}

impl Packet for MotionPredictionHints {
    const ID: u32 = 157;
}

impl Wire for MotionPredictionHints {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.velocity)?;
        io.bool(&mut self.on_ground)?;
        Ok(())
    }
}
