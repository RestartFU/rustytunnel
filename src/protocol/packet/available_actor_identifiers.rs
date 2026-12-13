use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvailableActorIdentifiers {
    pub serialised_entity_identifiers: Vec<u8>,
}

impl Packet for AvailableActorIdentifiers {
    const ID: u32 = 119;
}

impl Wire for AvailableActorIdentifiers {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bytes(&mut self.serialised_entity_identifiers)?;
        Ok(())
    }
}
