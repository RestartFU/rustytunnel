use crate::protocol::*;

pub mod constants {
    pub const NPC_REQUEST_ACTION_SET_ACTIONS: i32 = 0;
    pub const NPC_REQUEST_ACTION_EXECUTE_ACTION: i32 = 1;
    pub const NPC_REQUEST_ACTION_EXECUTE_CLOSING_COMMANDS: i32 = 2;
    pub const NPC_REQUEST_ACTION_SET_NAME: i32 = 3;
    pub const NPC_REQUEST_ACTION_SET_SKIN: i32 = 4;
    pub const NPC_REQUEST_ACTION_SET_INTERACT_TEXT: i32 = 5;
    pub const NPC_REQUEST_ACTION_EXECUTE_OPENING_COMMANDS: i32 = 6;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NPCRequest {
    pub entity_runtime_id: u64,
    pub request_type: u8,
    pub command_string: String,
    pub action_type: u8,
    pub scene_name: String,
}

impl Packet for NPCRequest {
    const ID: u32 = 98;
}

impl Wire for NPCRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.request_type)?;
        io.string(&mut self.command_string)?;
        io.u8(&mut self.action_type)?;
        io.string(&mut self.scene_name)?;
        Ok(())
    }
}
