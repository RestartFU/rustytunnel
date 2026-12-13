use crate::protocol::*;

pub mod constants {
    pub const NPC_DIALOGUE_ACTION_OPEN: i32 = 0;
    pub const NPC_DIALOGUE_ACTION_CLOSE: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NPCDialogue {
    pub entity_unique_id: u64,
    pub action_type: i32,
    pub dialogue: String,
    pub scene_name: String,
    pub npc_name: String,
    pub action_json: String,
}

impl Packet for NPCDialogue {
    const ID: u32 = 169;
}

impl Wire for NPCDialogue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u64(&mut self.entity_unique_id)?;
        io.var_i32(&mut self.action_type)?;
        io.string(&mut self.dialogue)?;
        io.string(&mut self.scene_name)?;
        io.string(&mut self.npc_name)?;
        io.string(&mut self.action_json)?;
        Ok(())
    }
}
