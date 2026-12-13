use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetActorLink {
    pub entity_link: EntityLink,
}

impl Packet for SetActorLink {
    const ID: u32 = 41;
}

impl Wire for SetActorLink {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.entity_link.marshal(io)?;
        Ok(())
    }
}
