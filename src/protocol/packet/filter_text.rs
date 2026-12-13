use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterText {
    pub text: String,
    pub from_server: bool,
}

impl Packet for FilterText {
    const ID: u32 = 163;
}

impl Wire for FilterText {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.text)?;
        io.bool(&mut self.from_server)?;
        Ok(())
    }
}
