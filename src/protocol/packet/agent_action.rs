use crate::protocol::*;

pub mod constants {
    pub const AGENT_ACTION_TYPE_ATTACK: i32 = 1;
    pub const AGENT_ACTION_TYPE_COLLECT: i32 = 2;
    pub const AGENT_ACTION_TYPE_DESTROY: i32 = 3;
    pub const AGENT_ACTION_TYPE_DETECT_REDSTONE: i32 = 4;
    pub const AGENT_ACTION_TYPE_DETECT_OBSTACLE: i32 = 5;
    pub const AGENT_ACTION_TYPE_DROP: i32 = 6;
    pub const AGENT_ACTION_TYPE_DROP_ALL: i32 = 7;
    pub const AGENT_ACTION_TYPE_INSPECT: i32 = 8;
    pub const AGENT_ACTION_TYPE_INSPECT_DATA: i32 = 9;
    pub const AGENT_ACTION_TYPE_INSPECT_ITEM_COUNT: i32 = 10;
    pub const AGENT_ACTION_TYPE_INSPECT_ITEM_DETAIL: i32 = 11;
    pub const AGENT_ACTION_TYPE_INSPECT_ITEM_SPACE: i32 = 12;
    pub const AGENT_ACTION_TYPE_INTERACT: i32 = 13;
    pub const AGENT_ACTION_TYPE_MOVE: i32 = 14;
    pub const AGENT_ACTION_TYPE_PLACE_BLOCK: i32 = 15;
    pub const AGENT_ACTION_TYPE_TILL: i32 = 16;
    pub const AGENT_ACTION_TYPE_TRANSFER_ITEM_TO: i32 = 17;
    pub const AGENT_ACTION_TYPE_TURN: i32 = 18;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentAction {
    pub identifier: String,
    pub action: i32,
    pub response: Vec<u8>,
}

impl Packet for AgentAction {
    const ID: u32 = 181;
}

impl Wire for AgentAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.identifier)?;
        io.i32(&mut self.action)?;
        io.byte_slice(&mut self.response)?;
        Ok(())
    }
}
