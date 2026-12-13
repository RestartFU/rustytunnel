use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetHealth {
    pub health: i32,
}

impl Packet for SetHealth {
    const ID: u32 = 42;
}

impl Wire for SetHealth {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.health)?;
        Ok(())
    }
}
