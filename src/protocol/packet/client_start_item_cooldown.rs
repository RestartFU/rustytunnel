use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientStartItemCooldown {
    pub category: String,
    pub duration: i32,
}

impl Packet for ClientStartItemCooldown {
    const ID: u32 = 176;
}

impl Wire for ClientStartItemCooldown {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.category)?;
        io.var_i32(&mut self.duration)?;
        Ok(())
    }
}
