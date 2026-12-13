use crate::protocol::*;

pub mod constants {
    pub const CAMERA_AIM_ASSIST_ACTION_SET: i32 = 0;
    pub const CAMERA_AIM_ASSIST_ACTION_CLEAR: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssist {
    pub preset: String,
    pub angle: Vec2,
    pub distance: f32,
    pub target_mode: u8,
    pub action: u8,
    pub show_debug_render: bool,
}

impl Packet for CameraAimAssist {
    const ID: u32 = 316;
}

impl Wire for CameraAimAssist {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.preset)?;
        io.vec2(&mut self.angle)?;
        io.f32(&mut self.distance)?;
        io.u8(&mut self.target_mode)?;
        io.u8(&mut self.action)?;
        io.bool(&mut self.show_debug_render)?;
        Ok(())
    }
}
