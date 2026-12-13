use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenSign {
    pub position: BlockPos,
    pub front_side: bool,
}

impl Packet for OpenSign {
    const ID: u32 = 303;
}

impl Wire for OpenSign {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.bool(&mut self.front_side)?;
        Ok(())
    }
}
