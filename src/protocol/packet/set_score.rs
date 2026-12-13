use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetScore {
    pub entries: Vec<ScoreboardEntry>,
}

impl Packet for SetScore {
    const ID: u32 = 108;
}

impl Wire for SetScore {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.entries, Wire::marshal)?;
        Ok(())
    }
}
