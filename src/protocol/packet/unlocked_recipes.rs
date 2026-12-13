use crate::protocol::*;

pub mod constants {
    pub const UNLOCKED_RECIPES_TYPE_EMPTY: i32 = 0;
    pub const UNLOCKED_RECIPES_TYPE_INITIALLY_UNLOCKED: i32 = 1;
    pub const UNLOCKED_RECIPES_TYPE_NEWLY_UNLOCKED: i32 = 2;
    pub const UNLOCKED_RECIPES_TYPE_REMOVE_UNLOCKED: i32 = 3;
    pub const UNLOCKED_RECIPES_TYPE_REMOVE_ALL_UNLOCKED: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnlockedRecipes {
    pub unlock_type: u32,
    pub recipes: Vec<String>,
}

impl Packet for UnlockedRecipes {
    const ID: u32 = 199;
}

impl Wire for UnlockedRecipes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.unlock_type)?;
        io.slice(&mut self.recipes, |v, io| io.string(v))?;
        Ok(())
    }
}
