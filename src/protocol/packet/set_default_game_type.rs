use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetDefaultGameType {
    pub game_type: i32,
}

impl Packet for SetDefaultGameType {
    const ID: u32 = 105;
}

impl Wire for SetDefaultGameType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.game_type)?;
        Ok(())
    }
}
