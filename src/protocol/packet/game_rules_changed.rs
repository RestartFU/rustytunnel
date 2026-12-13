use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameRulesChanged {
    pub game_rules: Vec<GameRule>,
}

impl Packet for GameRulesChanged {
    const ID: u32 = 72;
}

impl Wire for GameRulesChanged {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.game_rules, |v, io| v.marshal(io))?;
        Ok(())
    }
}
