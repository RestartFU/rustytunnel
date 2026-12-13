use crate::protocol::*;

pub mod constants {
    pub const SIMULATION_TYPE_GAME: i32 = 0;
    pub const SIMULATION_TYPE_EDITOR: i32 = 1;
    pub const SIMULATION_TYPE_TEST: i32 = 2;
    pub const SIMULATION_TYPE_INVALID: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimulationType {
    pub simulation_type: u8,
}

impl Packet for SimulationType {
    const ID: u32 = 168;
}

impl Wire for SimulationType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.simulation_type)?;
        Ok(())
    }
}
