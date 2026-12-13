use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HurtArmour {
    pub cause: i32,
    pub damage: i32,
    pub armour_slots: u64,
}

impl Packet for HurtArmour {
    const ID: u32 = 38;
}

impl Wire for HurtArmour {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.cause)?;
        io.var_i32(&mut self.damage)?;
        io.var_u64(&mut self.armour_slots)?;
        Ok(())
    }
}
