use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraPresets {
    pub presets: Vec<CameraPreset>,
}

impl Packet for CameraPresets {
    const ID: u32 = 198;
}

impl Wire for CameraPresets {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.presets, Wire::marshal)?;
        Ok(())
    }
}
