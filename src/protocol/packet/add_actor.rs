use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddActor {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub entity_type: String,
    pub position: Vec3,
    pub velocity: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub head_yaw: f32,
    pub body_yaw: f32,
    pub attributes: Vec<AttributeValue>,
    pub entity_metadata: EntityMetadata,
    pub entity_properties: EntityProperties,
    pub entity_links: Vec<EntityLink>,
    pub passenger_of_block: Option<PassengerOfBlockData>,
}

impl Packet for AddActor {
    const ID: u32 = 13;
}

impl Wire for AddActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.string(&mut self.entity_type)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.velocity)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.f32(&mut self.head_yaw)?;
        io.f32(&mut self.body_yaw)?;
        io.slice(&mut self.attributes, Wire::marshal)?;
        self.entity_metadata.marshal(io)?;
        self.entity_properties.marshal(io)?;
        io.slice(&mut self.entity_links, Wire::marshal)?;
        io.optional(&mut self.passenger_of_block, Wire::marshal)?;
        Ok(())
    }
}
