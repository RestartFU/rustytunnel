use crate::protocol::*;

pub mod constants {
    pub const LESSON_ACTION_START: i32 = 0;
    pub const LESSON_ACTION_COMPLETE: i32 = 1;
    pub const LESSON_ACTION_RESTART: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonProgress {
    pub identifier: String,
    pub action: i32,
    pub score: i32,
}

impl Packet for LessonProgress {
    const ID: u32 = 183;
}

impl Wire for LessonProgress {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action)?;
        io.var_i32(&mut self.score)?;
        io.string(&mut self.identifier)?;
        Ok(())
    }
}
