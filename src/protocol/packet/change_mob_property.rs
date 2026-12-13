use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeMobProperty {
    pub entity_unique_id: i64,
    pub property: String,
    pub bool_value: bool,
    pub string_value: String,
    pub int_value: i32,
    pub float_value: f32,
}

impl Packet for ChangeMobProperty {
    const ID: u32 = 182;
}

impl Wire for ChangeMobProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.string(&mut self.property)?;
        io.bool(&mut self.bool_value)?;
        io.string(&mut self.string_value)?;
        io.var_i32(&mut self.int_value)?;
        io.f32(&mut self.float_value)?;
        Ok(())
    }
}
