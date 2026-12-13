use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundRegisterAudioContent {
    pub registrations: Vec<AudioContentRegistrationEntry>,
}

impl Packet for ServerboundRegisterAudioContent {
    const ID: u32 = 360;
}

impl Wire for ServerboundRegisterAudioContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.registrations, Wire::marshal)?;
        Ok(())
    }
}
