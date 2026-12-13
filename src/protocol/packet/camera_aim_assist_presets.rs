use crate::protocol::*;

pub mod constants {
    pub const CAMERA_AUN_ASSIST_PRESET_OPERATION_SET: i32 = 0;
    pub const CAMERA_AUN_ASSIST_PRESET_OPERATION_ADD_TO_EXISTING: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistPresets {
    pub categories: Vec<CameraAimAssistCategory>,
    pub presets: Vec<CameraAimAssistPreset>,
    pub operation: u8,
}

impl Packet for CameraAimAssistPresets {
    const ID: u32 = 320;
}

impl Wire for CameraAimAssistPresets {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.categories, Wire::marshal)?;
        io.slice(&mut self.presets, Wire::marshal)?;
        io.u8(&mut self.operation)?;
        Ok(())
    }
}
