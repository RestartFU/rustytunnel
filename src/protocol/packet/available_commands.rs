use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvailableCommands {
    pub enum_values: Vec<String>,
    pub chained_subcommand_values: Vec<String>,
    pub suffixes: Vec<String>,
    pub enums: Vec<CommandEnum>,
    pub chained_subcommands: Vec<ChainedSubcommand>,
    pub commands: Vec<Command>,
    pub dynamic_enums: Vec<DynamicEnum>,
    pub constraints: Vec<CommandEnumConstraint>,
}

impl Packet for AvailableCommands {
    const ID: u32 = 76;
}

impl Wire for AvailableCommands {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.enum_values, |v, io| io.string(v))?;
        io.slice(&mut self.chained_subcommand_values, |v, io| io.string(v))?;
        io.slice(&mut self.suffixes, |v, io| io.string(v))?;
        io.slice(&mut self.enums, Wire::marshal)?;
        io.slice(&mut self.chained_subcommands, Wire::marshal)?;
        io.slice(&mut self.commands, Wire::marshal)?;
        io.slice(&mut self.dynamic_enums, Wire::marshal)?;
        io.slice(&mut self.constraints, Wire::marshal)?;
        Ok(())
    }
}
