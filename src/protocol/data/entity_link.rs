use crate::protocol::*;

pub mod constants {
    pub const ENTITY_LINK_REMOVE: i32 = 0;
    pub const ENTITY_LINK_RIDER: i32 = 1;
    pub const ENTITY_LINK_PASSENGER: i32 = 2;
    pub const PASSENGER_OF_BLOCK_EMOTE_STANDING: i32 = 0;
    pub const PASSENGER_OF_BLOCK_EMOTE_RIDING: i32 = 1;
    pub const PASSENGER_OF_BLOCK_EMOTE_LAYING: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityLink {
    pub ridden_entity_unique_id: i64,
    pub rider_entity_unique_id: i64,
    pub kind: u8,
    pub immediate: bool,
    pub rider_initiated: bool,
    pub vehicle_angular_velocity: f32,
}

impl Wire for EntityLink {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.ridden_entity_unique_id)?;
        io.var_i64(&mut self.rider_entity_unique_id)?;
        io.u8(&mut self.kind)?;
        io.bool(&mut self.immediate)?;
        io.bool(&mut self.rider_initiated)?;
        io.f32(&mut self.vehicle_angular_velocity)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PassengerOfBlockData {
    pub block_position: BlockPos,
    pub offset: Vec3,
    pub rotation: f32,
    pub rotation_limit: f32,
    pub emote_type: u8,
    pub block_type: u64,
    pub pack_uuid: Uuid,
}

impl Wire for PassengerOfBlockData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.block_position)?;
        io.vec3(&mut self.offset)?;
        io.f32(&mut self.rotation)?;
        io.f32(&mut self.rotation_limit)?;
        io.u8(&mut self.emote_type)?;
        io.u64(&mut self.block_type)?;
        io.uuid(&mut self.pack_uuid)?;
        Ok(())
    }
}
