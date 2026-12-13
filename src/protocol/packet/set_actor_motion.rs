use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetActorMotion {
    pub entity_runtime_id: u64,
    pub velocity: Vec3,
    pub tick: u64,
}

impl Packet for SetActorMotion {
    const ID: u32 = 40;
}

impl Wire for SetActorMotion {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.velocity)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
