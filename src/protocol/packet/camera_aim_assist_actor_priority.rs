use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistActorPriority {
    pub priority_data: Vec<CameraAimAssistActorPriorityData>,
}

impl Packet for CameraAimAssistActorPriority {
    const ID: u32 = 339;
}

impl Wire for CameraAimAssistActorPriority {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.priority_data, Wire::marshal)?;
        Ok(())
    }
}
