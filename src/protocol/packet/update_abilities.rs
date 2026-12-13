use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAbilities {
    pub ability_data: AbilityData,
}

impl Packet for UpdateAbilities {
    const ID: u32 = 187;
}

impl Wire for UpdateAbilities {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.ability_data.marshal(io)?;
        Ok(())
    }
}
