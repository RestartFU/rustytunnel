use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnParticleEffect {
    pub dimension: u8,
    pub entity_unique_id: i64,
    pub position: Vec3,
    pub particle_name: String,
    pub mo_lang_variables: Option<Vec<u8>>,
}

impl Packet for SpawnParticleEffect {
    const ID: u32 = 118;
}

impl Wire for SpawnParticleEffect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.dimension)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.vec3(&mut self.position)?;
        io.string(&mut self.particle_name)?;
        io.optional(&mut self.mo_lang_variables, |v, io| io.byte_slice(v))?;
        Ok(())
    }
}
