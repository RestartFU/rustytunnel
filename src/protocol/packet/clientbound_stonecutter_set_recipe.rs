use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundStonecutterSetRecipe {
    pub player_unique_id: i64,
    pub container_id: u8,
    pub recipe_index: i32,
}

impl Packet for ClientboundStonecutterSetRecipe {
    const ID: u32 = 355;
}

impl Wire for ClientboundStonecutterSetRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.player_unique_id)?;
        io.u8(&mut self.container_id)?;
        io.var_i32(&mut self.recipe_index)?;
        Ok(())
    }
}
