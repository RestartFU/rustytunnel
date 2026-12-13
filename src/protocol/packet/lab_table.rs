use crate::protocol::*;

pub mod constants {
    pub const LAB_TABLE_ACTION_COMBINE: i32 = 0;
    pub const LAB_TABLE_ACTION_REACT: i32 = 1;
    pub const LAB_TABLE_ACTION_RESET: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabTable {
    pub action_type: u8,
    pub position: BlockPos,
    pub reaction_type: u8,
}

impl Packet for LabTable {
    const ID: u32 = 109;
}

impl Wire for LabTable {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        io.block_pos(&mut self.position)?;
        io.u8(&mut self.reaction_type)?;
        Ok(())
    }
}
