use crate::protocol::*;

pub mod constants {
    pub const PREDICTION_TYPE_PLAYER: i32 = 0;
    pub const PREDICTION_TYPE_VEHICLE: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CorrectPlayerMovePrediction {
    pub prediction_type: u8,
    pub position: Vec3,
    pub delta: Vec3,
    pub rotation: Vec2,
    pub vehicle_angular_velocity: Option<f32>,
    pub on_ground: bool,
    pub tick: u64,
}

impl Packet for CorrectPlayerMovePrediction {
    const ID: u32 = 161;
}

impl Wire for CorrectPlayerMovePrediction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.prediction_type)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.delta)?;
        io.vec2(&mut self.rotation)?;
        io.optional(&mut self.vehicle_angular_velocity, |v, io| io.f32(v))?;
        io.bool(&mut self.on_ground)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
