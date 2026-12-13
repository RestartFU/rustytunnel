use crate::protocol::*;

pub mod constants {
    pub const RECIPE_UNLOCK_CONTEXT_NONE: i32 = 0;
    pub const RECIPE_UNLOCK_CONTEXT_ALWAYS_UNLOCKED: i32 = 1;
    pub const RECIPE_UNLOCK_CONTEXT_PLAYER_IN_WATER: i32 = 2;
    pub const RECIPE_UNLOCK_CONTEXT_PLAYER_HAS_MANY_ITEMS: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PotionContainerChangeRecipe {
    pub input_item_id: i32,
    pub reagent_item_id: i32,
    pub output_item_id: i32,
}

impl Wire for PotionContainerChangeRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.input_item_id)?;
        io.var_i32(&mut self.reagent_item_id)?;
        io.var_i32(&mut self.output_item_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PotionRecipe {
    pub input_potion_id: i32,
    pub input_potion_metadata: i32,
    pub reagent_item_id: i32,
    pub reagent_item_metadata: i32,
    pub output_potion_id: i32,
    pub output_potion_metadata: i32,
}

impl Wire for PotionRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.input_potion_id)?;
        io.var_i32(&mut self.input_potion_metadata)?;
        io.var_i32(&mut self.reagent_item_id)?;
        io.var_i32(&mut self.reagent_item_metadata)?;
        io.var_i32(&mut self.output_potion_id)?;
        io.var_i32(&mut self.output_potion_metadata)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecipeUnlockRequirement {
    pub context: i32,
    pub ingredients: Vec<ItemDescriptorCount>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapelessRecipe {
    pub recipe_id: String,
    pub input: Vec<ItemDescriptorCount>,
    pub output: Vec<ItemStack>,
    pub uuid: Uuid,
    pub block: String,
    pub priority: i32,
    pub unlock_requirement: Option<RecipeUnlockRequirement>,
    pub recipe_network_id: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserDataShapelessRecipe {
    pub shapeless_recipe: ShapelessRecipe,
}

impl Wire for UserDataShapelessRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.shapeless_recipe.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapelessChemistryRecipe {
    pub shapeless_recipe: ShapelessRecipe,
}

impl Wire for ShapelessChemistryRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.shapeless_recipe.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapedRecipe {
    pub recipe_id: String,
    pub width: i32,
    pub height: i32,
    pub input: Vec<ItemDescriptorCount>,
    pub output: Vec<ItemStack>,
    pub uuid: Uuid,
    pub block: String,
    pub priority: i32,
    pub assume_symmetry: bool,
    pub unlock_requirement: Option<RecipeUnlockRequirement>,
    pub recipe_network_id: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapedChemistryRecipe {
    pub shaped_recipe: ShapedRecipe,
}

impl Wire for ShapedChemistryRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.shaped_recipe.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiRecipe {
    pub uuid: Uuid,
    pub recipe_network_id: u32,
}

impl Wire for MultiRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmithingTransformRecipe {
    pub recipe_network_id: u32,
    pub recipe_id: String,
    pub template: ItemDescriptorCount,
    pub base: ItemDescriptorCount,
    pub addition: ItemDescriptorCount,
    pub result: ItemStack,
    pub block: String,
}

impl Wire for SmithingTransformRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        self.template.marshal(io)?;
        self.base.marshal(io)?;
        self.addition.marshal(io)?;
        self.result.marshal(io)?;
        io.string(&mut self.block)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmithingTrimRecipe {
    pub recipe_network_id: u32,
    pub recipe_id: String,
    pub template: ItemDescriptorCount,
    pub base: ItemDescriptorCount,
    pub addition: ItemDescriptorCount,
    pub block: String,
}

impl Wire for SmithingTrimRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        self.template.marshal(io)?;
        self.base.marshal(io)?;
        self.addition.marshal(io)?;
        io.string(&mut self.block)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}

impl Wire for RecipeUnlockRequirement {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.context)?;
        let mut present = self.context == 0;
        io.bool(&mut present)?;
        if present {
            io.slice(&mut self.ingredients, Wire::marshal)?;
        }
        Ok(())
    }
}

impl Wire for ShapelessRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        io.slice(&mut self.input, |v, io| v.marshal(io))?;
        io.slice(&mut self.output, |v, io| v.marshal(io))?;
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.block)?;
        io.var_i32(&mut self.priority)?;
        io.optional(&mut self.unlock_requirement, Wire::marshal)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}

impl Wire for ShapedRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        io.var_i32(&mut self.width)?;
        io.var_i32(&mut self.height)?;
        io.slice(&mut self.input, |v, io| v.marshal(io))?;
        ensure!(
            self.input.len() as i64 == i64::from(self.width) * i64::from(self.height),
            "invalid ShapedRecipe"
        );
        io.slice(&mut self.output, |v, io| v.marshal(io))?;
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.block)?;
        io.var_i32(&mut self.priority)?;
        io.bool(&mut self.assume_symmetry)?;
        io.optional(&mut self.unlock_requirement, Wire::marshal)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
