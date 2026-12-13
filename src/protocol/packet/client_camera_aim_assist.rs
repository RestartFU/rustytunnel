use crate::protocol::*;

pub mod constants {
    pub const CLIENT_CAMERA_AIM_ASSIST_ACTION_SET: i32 = 0;
    pub const CLIENT_CAMERA_AIM_ASSIST_ACTION_CLEAR: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCameraAimAssist {
    pub preset_id: String,
    pub action: u8,
    pub allow_aim_assist: bool,
}

impl Packet for ClientCameraAimAssist {
    const ID: u32 = 321;
}

impl Wire for ClientCameraAimAssist {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.preset_id)?;
        io.u8(&mut self.action)?;
        io.bool(&mut self.allow_aim_assist)?;
        Ok(())
    }
}
