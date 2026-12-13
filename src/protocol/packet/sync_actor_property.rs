use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyncActorProperty {
    pub property_data: Compound,
}

impl Packet for SyncActorProperty {
    const ID: u32 = 165;
}

impl Wire for SyncActorProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.nbt(&mut self.property_data)?;
        Ok(())
    }
}
