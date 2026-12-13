use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmoteList {
    pub player_runtime_id: u64,
    pub emote_pieces: Vec<Uuid>,
}

impl Packet for EmoteList {
    const ID: u32 = 152;
}

impl Wire for EmoteList {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.player_runtime_id)?;
        io.slice(&mut self.emote_pieces, |v, io| io.uuid(v))?;
        Ok(())
    }
}
