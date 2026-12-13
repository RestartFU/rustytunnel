use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameTestResults {
    pub name: String,
    pub succeeded: bool,
    pub error: String,
}

impl Packet for GameTestResults {
    const ID: u32 = 195;
}

impl Wire for GameTestResults {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.succeeded)?;
        io.string(&mut self.error)?;
        io.string(&mut self.name)?;
        Ok(())
    }
}
