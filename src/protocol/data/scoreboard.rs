use crate::protocol::*;

pub mod constants {
    pub const SCOREBOARD_IDENTITY_REMOVE: i32 = 0;
    pub const SCOREBOARD_IDENTITY_PLAYER: i32 = 1;
    pub const SCOREBOARD_IDENTITY_ENTITY: i32 = 2;
    pub const SCOREBOARD_IDENTITY_FAKE_PLAYER: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoreboardEntry {
    pub entry_id: i64,
    pub objective_name: String,
    pub score: i32,
    pub identity_type: u8,
    pub entity_unique_id: i64,
    pub display_name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoreboardIdentityEntry {
    pub entry_id: i64,
    pub entity_unique_id: Option<i64>,
}

impl Wire for ScoreboardIdentityEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entry_id)?;
        io.optional(&mut self.entity_unique_id, |v, io| io.var_i64(v))?;
        Ok(())
    }
}

impl Wire for ScoreboardEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut kind = self.identity_type as u32;
        io.var_u32(&mut kind)?;
        io.variant(
            kind,
            &["remove", "changeplayer", "changeentity", "changefakeplayer"],
        )?;
        self.identity_type = kind as u8;
        io.var_i64(&mut self.entry_id)?;
        if kind == 0 {
            let mut present = !self.objective_name.is_empty();
            io.bool(&mut present)?;
            if present {
                io.string(&mut self.objective_name)?;
            }
        } else {
            io.string(&mut self.objective_name)?;
            io.i32(&mut self.score)?;
            if kind == 3 {
                io.string(&mut self.display_name)?;
            } else {
                io.var_i64(&mut self.entity_unique_id)?;
            }
        }
        Ok(())
    }
}
