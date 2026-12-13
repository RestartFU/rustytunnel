use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyChanged {
    pub party_info: Option<PartyInfo>,
}

impl Packet for PartyChanged {
    const ID: u32 = 342;
}

impl Wire for PartyChanged {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.party_info, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyInfo {
    pub party_id: String,
    pub party_leader: bool,
}

impl Wire for PartyInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.party_id)?;
        io.bool(&mut self.party_leader)?;
        Ok(())
    }
}
