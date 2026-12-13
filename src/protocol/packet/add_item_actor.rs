use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddItemActor {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub item: ItemInstance,
    pub position: Vec3,
    pub velocity: Vec3,
    pub entity_metadata: EntityMetadata,
    pub from_fishing: bool,
}

impl Packet for AddItemActor {
    const ID: u32 = 15;
}

impl Wire for AddItemActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        self.item.marshal(io)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.velocity)?;
        self.entity_metadata.marshal(io)?;
        io.bool(&mut self.from_fishing)?;
        Ok(())
    }
}
