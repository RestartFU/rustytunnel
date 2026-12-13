use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddBehaviourTree {
    pub behaviour_tree: String,
}

impl Packet for AddBehaviourTree {
    const ID: u32 = 89;
}

impl Wire for AddBehaviourTree {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.behaviour_tree)?;
        Ok(())
    }
}
