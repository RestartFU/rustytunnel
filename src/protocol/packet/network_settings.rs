use crate::protocol::*;

pub mod constants {
    pub const COMPRESSION_ALGORITHM_FLATE: i32 = 0;
    pub const COMPRESSION_ALGORITHM_SNAPPY: i32 = 1;
    pub const COMPRESSION_ALGORITHM_NONE: i32 = 65535;
    pub const SCTP_RECOVERY_PROFILE_DEFAULT: i32 = 0;
    pub const SCTP_RECOVERY_PROFILE_FAST: i32 = 1;
    pub const SCTP_RECOVERY_PROFILE_BALANCED: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkSettings {
    pub compression_threshold: u16,
    pub compression_algorithm: u16,
    pub client_throttle: bool,
    pub client_throttle_threshold: u8,
    pub client_throttle_scalar: f32,
    pub sctp_recovery_profile: u8,
}

impl Packet for NetworkSettings {
    const ID: u32 = 143;
}

impl Wire for NetworkSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u16(&mut self.compression_threshold)?;
        io.u16(&mut self.compression_algorithm)?;
        io.bool(&mut self.client_throttle)?;
        io.u8(&mut self.client_throttle_threshold)?;
        io.f32(&mut self.client_throttle_scalar)?;
        io.u8(&mut self.sctp_recovery_profile)?;
        Ok(())
    }
}
