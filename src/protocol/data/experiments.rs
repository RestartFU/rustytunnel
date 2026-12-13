use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExperimentData {
    pub name: String,
    pub enabled: bool,
}

impl Wire for ExperimentData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
