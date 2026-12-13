use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeathInfo {
    pub cause: String,
    pub messages: Vec<String>,
}

impl Packet for DeathInfo {
    const ID: u32 = 189;
}

impl Wire for DeathInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.cause)?;
        io.slice(&mut self.messages, |v, io| io.string(v))?;
        Ok(())
    }
}
