use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JigsawStructureData {
    pub structure_data: Compound,
}

impl Packet for JigsawStructureData {
    const ID: u32 = 313;
}

impl Wire for JigsawStructureData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.nbt(&mut self.structure_data)?;
        Ok(())
    }
}
