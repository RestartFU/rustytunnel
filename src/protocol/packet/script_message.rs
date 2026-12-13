use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptMessage {
    pub identifier: String,
    pub data: Vec<u8>,
}

impl Packet for ScriptMessage {
    const ID: u32 = 177;
}

impl Wire for ScriptMessage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.identifier)?;
        io.byte_slice(&mut self.data)?;
        Ok(())
    }
}
