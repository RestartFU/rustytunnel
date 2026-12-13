use crate::protocol::*;

pub mod constants {
    pub const CONTAINER_DATA_FURNACE_TICK_COUNT: i32 = 0;
    pub const CONTAINER_DATA_FURNACE_LIT_TIME: i32 = 1;
    pub const CONTAINER_DATA_FURNACE_LIT_DURATION: i32 = 2;
    pub const CONTAINER_DATA_FURNACE_FUEL_AUX: i32 = 4;
    pub const CONTAINER_DATA_BREWING_STAND_BREW_TIME: i32 = 0;
    pub const CONTAINER_DATA_BREWING_STAND_FUEL_AMOUNT: i32 = 1;
    pub const CONTAINER_DATA_BREWING_STAND_FUEL_TOTAL: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerSetData {
    pub window_id: u8,
    pub key: i32,
    pub value: i32,
}

impl Packet for ContainerSetData {
    const ID: u32 = 51;
}

impl Wire for ContainerSetData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.var_i32(&mut self.key)?;
        io.var_i32(&mut self.value)?;
        Ok(())
    }
}
