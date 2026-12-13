use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeDefinitionList {
    pub biome_definitions: Vec<BiomeDefinition>,
    pub string_list: Vec<String>,
}

impl Packet for BiomeDefinitionList {
    const ID: u32 = 122;
}

impl Wire for BiomeDefinitionList {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.biome_definitions, Wire::marshal)?;
        io.slice(&mut self.string_list, |v, io| io.string(v))?;
        Ok(())
    }
}
