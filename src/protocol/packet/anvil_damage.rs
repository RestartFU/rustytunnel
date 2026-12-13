use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnvilDamage {
    pub anvil_position: BlockPos,
}

impl Packet for AnvilDamage {
    const ID: u32 = 141;
}

impl Wire for AnvilDamage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.anvil_position)?;
        Ok(())
    }
}
