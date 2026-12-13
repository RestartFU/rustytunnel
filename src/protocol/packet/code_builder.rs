use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilder {
    pub url: String,
    pub should_open_code_builder: bool,
}

impl Packet for CodeBuilder {
    const ID: u32 = 150;
}

impl Wire for CodeBuilder {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.url)?;
        io.bool(&mut self.should_open_code_builder)?;
        Ok(())
    }
}
