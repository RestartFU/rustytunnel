use crate::protocol::*;

pub mod constants {
    pub const INTERACT_ACTION_LEAVE_VEHICLE: i32 = 3;
    pub const INTERACT_ACTION_MOUSE_OVER_ENTITY: i32 = 4;
    pub const INTERACT_ACTION_NPC_OPEN: i32 = 5;
    pub const INTERACT_ACTION_OPEN_INVENTORY: i32 = 6;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interact {
    pub action_type: u8,
    pub target_entity_runtime_id: u64,
    pub position: Option<Vec3>,
}

impl Packet for Interact {
    const ID: u32 = 33;
}

impl Wire for Interact {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        io.var_u64(&mut self.target_entity_runtime_id)?;
        io.optional(&mut self.position, |v, io| io.vec3(v))?;
        Ok(())
    }
}
