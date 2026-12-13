use crate::protocol::*;

pub mod constants {
    pub const VIOLATION_TYPE_MALFORMED: i32 = 0;
    pub const VIOLATION_SEVERITY_WARNING: i32 = 0;
    pub const VIOLATION_SEVERITY_FINAL_WARNING: i32 = 1;
    pub const VIOLATION_SEVERITY_TERMINATING_CONNECTION: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PacketViolationWarning {
    pub kind: i32,
    pub severity: i32,
    pub packet_id: i32,
    pub violation_context: String,
}

impl Packet for PacketViolationWarning {
    const ID: u32 = 156;
}

impl Wire for PacketViolationWarning {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.kind)?;
        io.var_i32(&mut self.severity)?;
        io.var_i32(&mut self.packet_id)?;
        io.string(&mut self.violation_context)?;
        Ok(())
    }
}
