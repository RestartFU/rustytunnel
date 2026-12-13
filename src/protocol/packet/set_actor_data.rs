use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetActorData {
    pub entity_runtime_id: u64,
    pub entity_metadata: EntityMetadata,
    pub entity_properties: EntityProperties,
    pub tick: u64,
}

impl Packet for SetActorData {
    const ID: u32 = 39;
}

impl Wire for SetActorData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        self.entity_metadata.marshal(io)?;
        self.entity_properties.marshal(io)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
