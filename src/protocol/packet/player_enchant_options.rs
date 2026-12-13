use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerEnchantOptions {
    pub options: Vec<EnchantmentOption>,
}

impl Packet for PlayerEnchantOptions {
    const ID: u32 = 146;
}

impl Wire for PlayerEnchantOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.options, Wire::marshal)?;
        Ok(())
    }
}
