use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundStonecutterSetRecipe {
    pub container_id: u8,
    pub recipe_index: i32,
}

impl Packet for ServerboundStonecutterSetRecipe {
    const ID: u32 = 354;
}

impl Wire for ServerboundStonecutterSetRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.container_id)?;
        io.var_i32(&mut self.recipe_index)?;
        Ok(())
    }
}
