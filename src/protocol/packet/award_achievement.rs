use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AwardAchievement {
    pub achievement_id: i32,
}

impl Packet for AwardAchievement {
    const ID: u32 = 309;
}

impl Wire for AwardAchievement {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.achievement_id)?;
        Ok(())
    }
}
