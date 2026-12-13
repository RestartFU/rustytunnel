use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddPlayer {
    pub uuid: Uuid,
    pub username: String,
    pub entity_runtime_id: u64,
    pub platform_chat_id: String,
    pub position: Vec3,
    pub velocity: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub head_yaw: f32,
    pub held_item: ItemInstance,
    pub game_type: i32,
    pub entity_metadata: EntityMetadata,
    pub entity_properties: EntityProperties,
    pub ability_data: AbilityData,
    pub entity_links: Vec<EntityLink>,
    pub passenger_of_block: Option<PassengerOfBlockData>,
    pub device_id: String,
    pub build_platform: i32,
}

impl Packet for AddPlayer {
    const ID: u32 = 12;
}

impl Wire for AddPlayer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.username)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.string(&mut self.platform_chat_id)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.velocity)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.f32(&mut self.head_yaw)?;
        self.held_item.marshal(io)?;
        io.var_i32(&mut self.game_type)?;
        self.entity_metadata.marshal(io)?;
        self.entity_properties.marshal(io)?;
        self.ability_data.marshal(io)?;
        io.slice(&mut self.entity_links, Wire::marshal)?;
        io.optional(&mut self.passenger_of_block, Wire::marshal)?;
        io.string(&mut self.device_id)?;
        io.i32(&mut self.build_platform)?;
        Ok(())
    }
}
