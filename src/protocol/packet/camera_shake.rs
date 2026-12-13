use crate::protocol::*;

pub mod constants {
    pub const CAMERA_SHAKE_TYPE_POSITIONAL: i32 = 0;
    pub const CAMERA_SHAKE_TYPE_ROTATIONAL: i32 = 1;
    pub const CAMERA_SHAKE_ACTION_ADD: i32 = 0;
    pub const CAMERA_SHAKE_ACTION_STOP: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraShake {
    pub intensity: f32,
    pub duration: f32,
    pub kind: u8,
    pub action: u8,
}

impl Packet for CameraShake {
    const ID: u32 = 159;
}

impl Wire for CameraShake {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.intensity)?;
        io.f32(&mut self.duration)?;
        io.u8(&mut self.kind)?;
        io.u8(&mut self.action)?;
        Ok(())
    }
}
