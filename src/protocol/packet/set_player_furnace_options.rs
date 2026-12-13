use crate::protocol::*;

pub mod constants {
    pub const FURNACE_TYPE_NONE: i32 = 0;
    pub const FURNACE_TYPE_FURNACE: i32 = 1;
    pub const FURNACE_TYPE_BLAST_FURNACE: i32 = 2;
    pub const FURNACE_TYPE_SMOKER: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPlayerFurnaceOptions {
    pub furnace_type: u8,
    pub furnace_options: FurnaceOptions,
}

impl Packet for SetPlayerFurnaceOptions {
    const ID: u32 = 351;
}

impl Wire for SetPlayerFurnaceOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.furnace_type)?;
        self.furnace_options.marshal(io)?;
        Ok(())
    }
}
