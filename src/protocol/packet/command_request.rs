use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandRequest {
    pub command_line: String,
    pub command_origin: CommandOrigin,
    pub internal: bool,
    pub version: String,
}

impl Packet for CommandRequest {
    const ID: u32 = 77;
}

impl Wire for CommandRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.command_line)?;
        self.command_origin.marshal(io)?;
        io.bool(&mut self.internal)?;
        io.string(&mut self.version)?;
        Ok(())
    }
}
