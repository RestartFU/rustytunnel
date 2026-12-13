use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraInstruction {
    pub set: Option<CameraInstructionSet>,
    pub clear: Option<bool>,
    pub fade: Option<CameraInstructionFade>,
    pub target: Option<CameraInstructionTarget>,
    pub remove_target: Option<bool>,
    pub field_of_view: Option<CameraInstructionFieldOfView>,
    pub spline: Option<CameraSplineInstruction>,
    pub attach_to_entity: Option<i64>,
    pub detach_from_entity: Option<bool>,
}

impl Packet for CameraInstruction {
    const ID: u32 = 300;
}

impl Wire for CameraInstruction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.set, Wire::marshal)?;
        io.optional(&mut self.clear, |v, io| io.bool(v))?;
        io.optional(&mut self.fade, Wire::marshal)?;
        io.optional(&mut self.target, Wire::marshal)?;
        io.optional(&mut self.remove_target, |v, io| io.bool(v))?;
        io.optional(&mut self.field_of_view, Wire::marshal)?;
        io.optional(&mut self.spline, Wire::marshal)?;
        io.optional(&mut self.attach_to_entity, |v, io| io.i64(v))?;
        io.optional(&mut self.detach_from_entity, |v, io| io.bool(v))?;
        Ok(())
    }
}
