use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityProperties {
    pub integer_properties: Vec<IntegerEntityProperty>,
    pub float_properties: Vec<FloatEntityProperty>,
}

impl Wire for EntityProperties {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.integer_properties, Wire::marshal)?;
        io.slice(&mut self.float_properties, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntegerEntityProperty {
    pub index: u32,
    pub value: i32,
}

impl Wire for IntegerEntityProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.index)?;
        io.var_i32(&mut self.value)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatEntityProperty {
    pub index: u32,
    pub value: f32,
}

impl Wire for FloatEntityProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.index)?;
        io.f32(&mut self.value)?;
        Ok(())
    }
}
