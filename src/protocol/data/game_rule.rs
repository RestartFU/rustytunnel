use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameRule {
    pub name: String,
    pub can_be_modified_by_player: bool,
    pub value: Value,
}

impl Wire for GameRule {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.bool(&mut self.can_be_modified_by_player)?;
        let mut k = match self.value {
            Value::End => 0,
            Value::Bool(_) => 1,
            Value::Uint(_) => 2,
            Value::Float(_) => 3,
            _ => bail!("invalid rule"),
        };
        io.var_u32(&mut k)?;
        if io.reading() {
            self.value = match k {
                0 => Value::End,
                1 => Value::Bool(false),
                2 => Value::Uint(0),
                3 => Value::Float(0.),
                _ => bail!("invalid rule"),
            };
        }
        match &mut self.value {
            Value::End => Ok(()),
            Value::Bool(v) => io.bool(v),
            Value::Uint(v) => io.u32(v),
            Value::Float(v) => io.f32(v),
            _ => bail!("invalid rule"),
        }
    }
}
