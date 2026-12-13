use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetTime {
    pub time: i32,
}

impl Packet for SetTime {
    const ID: u32 = 10;
}

impl Wire for SetTime {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.time)?;
        Ok(())
    }
}
