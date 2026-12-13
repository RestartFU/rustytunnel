use crate::protocol::*;

pub mod constants {
    pub const ATTRIBUTE_MODIFIER_OPERATION_ADDITION: i32 = 0;
    pub const ATTRIBUTE_MODIFIER_OPERATION_MULTIPLY_BASE: i32 = 1;
    pub const ATTRIBUTE_MODIFIER_OPERATION_MULTIPLY_TOTAL: i32 = 2;
    pub const ATTRIBUTE_MODIFIER_OPERATION_CAP: i32 = 3;
    pub const ATTRIBUTE_MODIFIER_OPERAND_MIN: i32 = 0;
    pub const ATTRIBUTE_MODIFIER_OPERAND_MAX: i32 = 1;
    pub const ATTRIBUTE_MODIFIER_OPERAND_CURRENT: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeValue {
    pub name: String,
    pub value: f32,
    pub max: f32,
    pub min: f32,
}

impl Wire for AttributeValue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.f32(&mut self.min)?;
        io.f32(&mut self.value)?;
        io.f32(&mut self.max)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attribute {
    pub attribute_value: AttributeValue,
    pub default_min: f32,
    pub default_max: f32,
    pub default_value: f32,
    pub modifiers: Vec<AttributeModifier>,
}

impl Wire for Attribute {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.attribute_value.min)?;
        io.f32(&mut self.attribute_value.max)?;
        io.f32(&mut self.attribute_value.value)?;
        io.f32(&mut self.default_min)?;
        io.f32(&mut self.default_max)?;
        io.f32(&mut self.default_value)?;
        io.string(&mut self.attribute_value.name)?;
        io.slice(&mut self.modifiers, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeModifier {
    pub id: String,
    pub name: String,
    pub amount: f32,
    pub operation: i32,
    pub operand: i32,
    pub serializable: bool,
}

impl Wire for AttributeModifier {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.id)?;
        io.string(&mut self.name)?;
        io.f32(&mut self.amount)?;
        io.i32(&mut self.operation)?;
        io.i32(&mut self.operand)?;
        io.bool(&mut self.serializable)?;
        Ok(())
    }
}
