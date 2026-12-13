use crate::protocol::*;

pub mod constants {
    pub const GAME_TEST_REQUEST_ROTATION0: i32 = 0;
    pub const GAME_TEST_REQUEST_ROTATION90: i32 = 1;
    pub const GAME_TEST_REQUEST_ROTATION180: i32 = 2;
    pub const GAME_TEST_REQUEST_ROTATION270: i32 = 3;
    pub const GAME_TEST_REQUEST_ROTATION360: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameTestRequest {
    pub name: String,
    pub rotation: u8,
    pub repetitions: i32,
    pub position: BlockPos,
    pub stop_on_error: bool,
    pub tests_per_row: i32,
    pub max_tests_per_batch: i32,
}

impl Packet for GameTestRequest {
    const ID: u32 = 194;
}

impl Wire for GameTestRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.max_tests_per_batch)?;
        io.var_i32(&mut self.repetitions)?;
        io.u8(&mut self.rotation)?;
        io.bool(&mut self.stop_on_error)?;
        io.block_pos(&mut self.position)?;
        io.var_i32(&mut self.tests_per_row)?;
        io.string(&mut self.name)?;
        Ok(())
    }
}
