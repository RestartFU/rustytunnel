use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetDifficulty {
    pub difficulty: u32,
}

impl Packet for SetDifficulty {
    const ID: u32 = 60;
}

impl Wire for SetDifficulty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.difficulty)?;
        Ok(())
    }
}
