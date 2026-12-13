use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoveObjective {
    pub objective_name: String,
}

impl Packet for RemoveObjective {
    const ID: u32 = 106;
}

impl Wire for RemoveObjective {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.objective_name)?;
        Ok(())
    }
}
