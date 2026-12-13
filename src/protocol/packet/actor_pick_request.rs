use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActorPickRequest {
    pub entity_unique_id: i64,
    pub hot_bar_slot: u8,
    pub with_data: bool,
}

impl Packet for ActorPickRequest {
    const ID: u32 = 35;
}

impl Wire for ActorPickRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.u8(&mut self.hot_bar_slot)?;
        io.bool(&mut self.with_data)?;
        Ok(())
    }
}
