use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimPattern {
    pub item_name: String,
    pub pattern_id: String,
}

impl Wire for TrimPattern {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.item_name)?;
        io.string(&mut self.pattern_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimMaterial {
    pub material_id: String,
    pub colour: String,
    pub item_name: String,
}

impl Wire for TrimMaterial {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.material_id)?;
        io.string(&mut self.colour)?;
        io.string(&mut self.item_name)?;
        Ok(())
    }
}
