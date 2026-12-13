use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowProfile {
    pub xuid: String,
}

impl Packet for ShowProfile {
    const ID: u32 = 104;
}

impl Wire for ShowProfile {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.xuid)?;
        Ok(())
    }
}
