use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapCreateLockedCopy {
    pub original_map_id: i64,
    pub new_map_id: i64,
}

impl Packet for MapCreateLockedCopy {
    const ID: u32 = 131;
}

impl Wire for MapCreateLockedCopy {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.original_map_id)?;
        io.var_i64(&mut self.new_map_id)?;
        Ok(())
    }
}
