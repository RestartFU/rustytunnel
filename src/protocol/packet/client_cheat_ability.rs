use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCheatAbility {
    pub ability_data: AbilityData,
}

impl Packet for ClientCheatAbility {
    const ID: u32 = 197;
}

impl Wire for ClientCheatAbility {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.ability_data.marshal(io)?;
        Ok(())
    }
}
