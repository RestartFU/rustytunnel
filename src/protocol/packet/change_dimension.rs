use crate::protocol::*;

pub mod constants {
    pub const DIMENSION_OVERWORLD: i32 = 0;
    pub const DIMENSION_NETHER: i32 = 1;
    pub const DIMENSION_END: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeDimension {
    pub dimension: i32,
    pub position: Vec3,
    pub respawn: bool,
    pub loading_screen_id: Option<u32>,
}

impl Packet for ChangeDimension {
    const ID: u32 = 61;
}

impl Wire for ChangeDimension {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.dimension)?;
        io.vec3(&mut self.position)?;
        io.bool(&mut self.respawn)?;
        io.optional(&mut self.loading_screen_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
