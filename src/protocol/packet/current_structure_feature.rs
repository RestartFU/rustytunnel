use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurrentStructureFeature {
    pub current_feature: String,
}

impl Packet for CurrentStructureFeature {
    const ID: u32 = 314;
}

impl Wire for CurrentStructureFeature {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.current_feature)?;
        Ok(())
    }
}
