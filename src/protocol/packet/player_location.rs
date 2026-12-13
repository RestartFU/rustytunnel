use crate::protocol::*;

pub mod constants {
    pub const PLAYER_LOCATION_TYPE_COORDINATES: i32 = 0;
    pub const PLAYER_LOCATION_TYPE_HIDE: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerLocation {
    pub kind: i32,
    pub entity_unique_id: i64,
    pub position: Vec3,
}

impl Packet for PlayerLocation {
    const ID: u32 = 326;
}

impl Wire for PlayerLocation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        {
            let mut x = self.kind as _;
            io.var_u32(&mut x)?;
            self.kind = x as _;
        }
        io.var_i32(&mut self.kind)?;
        match self.kind {
            0 => {
                io.vec3(&mut self.position)?;
            }
            1 => {}
            _ => bail!("invalid PlayerLocation variant"),
        }
        Ok(())
    }
}
