use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerPlayerPostMovePosition {
    pub position: Vec3,
}

impl Packet for ServerPlayerPostMovePosition {
    const ID: u32 = 16;
}

impl Wire for ServerPlayerPostMovePosition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        Ok(())
    }
}
