use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftingData {
    pub shaped_recipes: Vec<ShapedRecipe>,
    pub shapeless_recipes: Vec<ShapelessRecipe>,
    pub multi_recipes: Vec<MultiRecipe>,
    pub user_data_shapeless_recipes: Vec<UserDataShapelessRecipe>,
    pub shapeless_chemistry_recipes: Vec<ShapelessChemistryRecipe>,
    pub shaped_chemistry_recipes: Vec<ShapedChemistryRecipe>,
    pub smithing_transform_recipes: Vec<SmithingTransformRecipe>,
    pub smithing_trim_recipes: Vec<SmithingTrimRecipe>,
    pub potion_recipes: Vec<PotionRecipe>,
    pub potion_container_change_recipes: Vec<PotionContainerChangeRecipe>,
    pub material_reducers: Vec<MaterialReducer>,
    pub clear_recipes: bool,
}

impl Packet for CraftingData {
    const ID: u32 = 52;
}

impl Wire for CraftingData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.shaped_recipes, Wire::marshal)?;
        io.slice(&mut self.shapeless_recipes, Wire::marshal)?;
        io.slice(&mut self.multi_recipes, Wire::marshal)?;
        io.slice(&mut self.user_data_shapeless_recipes, Wire::marshal)?;
        io.slice(&mut self.shapeless_chemistry_recipes, Wire::marshal)?;
        io.slice(&mut self.shaped_chemistry_recipes, Wire::marshal)?;
        io.slice(&mut self.smithing_transform_recipes, Wire::marshal)?;
        io.slice(&mut self.smithing_trim_recipes, Wire::marshal)?;
        io.slice(&mut self.potion_recipes, Wire::marshal)?;
        io.slice(&mut self.potion_container_change_recipes, Wire::marshal)?;
        io.slice(&mut self.material_reducers, |v, io| v.marshal(io))?;
        io.bool(&mut self.clear_recipes)?;
        Ok(())
    }
}
