use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerFog {
    pub stack: Vec<String>,
}

impl Packet for PlayerFog {
    const ID: u32 = 160;
}

impl Wire for PlayerFog {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.stack, |v, io| io.string(v))?;
        Ok(())
    }
}
