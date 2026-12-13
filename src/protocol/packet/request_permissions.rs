use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestPermissions {
    pub entity_unique_id: i64,
    pub permission_level: i32,
    pub requested_permissions: u16,
}

impl Packet for RequestPermissions {
    const ID: u32 = 185;
}

impl Wire for RequestPermissions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.var_i32(&mut self.permission_level)?;
        io.u16(&mut self.requested_permissions)?;
        Ok(())
    }
}
