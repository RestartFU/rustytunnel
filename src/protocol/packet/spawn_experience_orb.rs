use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnExperienceOrb {
    pub position: Vec3,
    pub experience_amount: i32,
}

impl Packet for SpawnExperienceOrb {
    const ID: u32 = 66;
}

impl Wire for SpawnExperienceOrb {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.experience_amount)?;
        Ok(())
    }
}
