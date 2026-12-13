use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPassengerOfBlock {
    pub passenger_unique_id: i64,
    pub data: Option<PassengerOfBlockData>,
}

impl Packet for SetPassengerOfBlock {
    const ID: u32 = 357;
}

impl Wire for SetPassengerOfBlock {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.passenger_unique_id)?;
        io.optional(&mut self.data, Wire::marshal)?;
        Ok(())
    }
}
