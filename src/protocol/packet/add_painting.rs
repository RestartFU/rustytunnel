use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddPainting {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub position: Vec3,
    pub direction: i32,
    pub title: String,
}

impl Packet for AddPainting {
    const ID: u32 = 22;
}

impl Wire for AddPainting {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.direction)?;
        io.string(&mut self.title)?;
        Ok(())
    }
}
