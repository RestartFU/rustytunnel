use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Camera {
    pub camera_entity_unique_id: i64,
    pub target_player_unique_id: i64,
}

impl Packet for Camera {
    const ID: u32 = 73;
}

impl Wire for Camera {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.camera_entity_unique_id)?;
        io.var_i64(&mut self.target_player_unique_id)?;
        Ok(())
    }
}
