use crate::protocol::*;

pub mod constants {
    pub const GENERATOR_LEGACY: i32 = 0;
    pub const GENERATOR_OVERWORLD: i32 = 1;
    pub const GENERATOR_FLAT: i32 = 2;
    pub const GENERATOR_NETHER: i32 = 3;
    pub const GENERATOR_END: i32 = 4;
    pub const GENERATOR_VOID: i32 = 5;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DimensionDefinition {
    pub name: String,
    pub minimum_y: i32,
    pub height_range: i32,
    pub generator: i32,
    pub dimension_type: i32,
    pub pack_id: Uuid,
    pub default_biome: String,
    pub cloud_height: i32,
    pub render_clouds: bool,
}

impl Wire for DimensionDefinition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.var_i32(&mut self.minimum_y)?;
        io.var_i32(&mut self.height_range)?;
        io.var_i32(&mut self.generator)?;
        io.var_i32(&mut self.dimension_type)?;
        io.uuid(&mut self.pack_id)?;
        io.string(&mut self.default_biome)?;
        io.var_i32(&mut self.cloud_height)?;
        io.bool(&mut self.render_clouds)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenerationFeature {
    pub name: String,
    pub json: Vec<u8>,
}

impl Wire for GenerationFeature {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.byte_slice(&mut self.json)?;
        Ok(())
    }
}
