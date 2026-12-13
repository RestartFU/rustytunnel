use crate::protocol::*;

pub mod constants {
    pub const COMMAND_OUTPUT_TYPE_NONE: i32 = 0;
    pub const COMMAND_OUTPUT_TYPE_LAST_OUTPUT: i32 = 1;
    pub const COMMAND_OUTPUT_TYPE_SILENT: i32 = 2;
    pub const COMMAND_OUTPUT_TYPE_ALL_OUTPUT: i32 = 3;
    pub const COMMAND_OUTPUT_TYPE_DATA_SET: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOutput {
    pub command_origin: CommandOrigin,
    pub output_type: u8,
    pub success_count: u32,
    pub output_messages: Vec<CommandOutputMessage>,
    pub data_set: Option<String>,
}

impl Packet for CommandOutput {
    const ID: u32 = 79;
}

impl Wire for CommandOutput {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.command_origin.marshal(io)?;
        io.command_output_types(&mut self.output_type)?;
        io.u32(&mut self.success_count)?;
        io.slice(&mut self.output_messages, Wire::marshal)?;
        io.optional(&mut self.data_set, |v, io| io.string(v))?;
        Ok(())
    }
}
