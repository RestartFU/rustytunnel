use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundMatchmakingCancel {}

impl Packet for ServerboundMatchmakingCancel {
    const ID: u32 = 356;
}

impl Wire for ServerboundMatchmakingCancel {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
