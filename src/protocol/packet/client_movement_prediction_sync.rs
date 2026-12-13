use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientMovementPredictionSync {
    pub actor_flags: Bitset,
    pub bounding_box_scale: f32,
    pub bounding_box_width: f32,
    pub bounding_box_height: f32,
    pub movement_speed: f32,
    pub underwater_movement_speed: f32,
    pub lava_movement_speed: f32,
    pub jump_strength: f32,
    pub health: f32,
    pub hunger: f32,
    pub friction_modifier: f32,
    pub bounciness: f32,
    pub air_drag_modifier: f32,
    pub entity_unique_id: i64,
    pub flying: bool,
}

impl Packet for ClientMovementPredictionSync {
    const ID: u32 = 322;
}

impl Wire for ClientMovementPredictionSync {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.actor_flags.marshal(io)?;
        io.f32(&mut self.bounding_box_scale)?;
        io.f32(&mut self.bounding_box_width)?;
        io.f32(&mut self.bounding_box_height)?;
        io.f32(&mut self.movement_speed)?;
        io.f32(&mut self.underwater_movement_speed)?;
        io.f32(&mut self.lava_movement_speed)?;
        io.f32(&mut self.jump_strength)?;
        io.f32(&mut self.health)?;
        io.f32(&mut self.hunger)?;
        io.f32(&mut self.friction_modifier)?;
        io.f32(&mut self.bounciness)?;
        io.f32(&mut self.air_drag_modifier)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.bool(&mut self.flying)?;
        Ok(())
    }
}
