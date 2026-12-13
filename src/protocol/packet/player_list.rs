use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerList {
    pub entries: Vec<PlayerListEntry>,
}

impl Packet for PlayerList {
    const ID: u32 = 63;
}

impl Wire for PlayerList {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.entries, Wire::marshal)?;
        Ok(())
    }
}
