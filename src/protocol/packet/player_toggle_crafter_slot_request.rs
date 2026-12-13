use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerToggleCrafterSlotRequest {
    pub pos_x: i32,
    pub pos_y: i32,
    pub pos_z: i32,
    pub slot: u8,
    pub disabled: bool,
}

impl Packet for PlayerToggleCrafterSlotRequest {
    const ID: u32 = 306;
}

impl Wire for PlayerToggleCrafterSlotRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.pos_x)?;
        io.i32(&mut self.pos_y)?;
        io.i32(&mut self.pos_z)?;
        io.u8(&mut self.slot)?;
        io.bool(&mut self.disabled)?;
        Ok(())
    }
}
