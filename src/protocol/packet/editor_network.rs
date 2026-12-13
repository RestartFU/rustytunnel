use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditorNetwork {
    pub route_to_manager: bool,
    pub raw_variant_name: String,
    pub raw_variant_data: String,
}

impl Packet for EditorNetwork {
    const ID: u32 = 190;
}

impl Wire for EditorNetwork {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.route_to_manager)?;
        io.string(&mut self.raw_variant_name)?;
        io.string(&mut self.raw_variant_data)?;
        Ok(())
    }
}
