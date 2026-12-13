use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphicsOverrideParameter {
    pub values: Vec<ParameterKeyframeValue>,
    pub float_value: Option<f32>,
    pub vec3_value: Option<Vec3>,
    pub biome_identifier: String,
    pub player_identifier: Option<String>,
    pub parameter_type: u8,
    pub reset: bool,
}

impl Packet for GraphicsOverrideParameter {
    const ID: u32 = 331;
}

impl Wire for GraphicsOverrideParameter {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.values, Wire::marshal)?;
        io.optional(&mut self.float_value, |v, io| io.f32(v))?;
        io.optional(&mut self.vec3_value, |v, io| io.vec3(v))?;
        io.string(&mut self.biome_identifier)?;
        io.optional(&mut self.player_identifier, |v, io| io.string(v))?;
        io.u8(&mut self.parameter_type)?;
        io.bool(&mut self.reset)?;
        Ok(())
    }
}
