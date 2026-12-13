use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSpline {
    pub splines: Vec<CameraSplineDefinition>,
}

impl Packet for CameraSpline {
    const ID: u32 = 338;
}

impl Wire for CameraSpline {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.splines, Wire::marshal)?;
        Ok(())
    }
}
