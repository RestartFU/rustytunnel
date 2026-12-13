use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsCommand {
    pub command_line: String,
    pub suppress_output: bool,
}

impl Packet for SettingsCommand {
    const ID: u32 = 140;
}

impl Wire for SettingsCommand {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.command_line)?;
        io.bool(&mut self.suppress_output)?;
        Ok(())
    }
}
