use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocatorBar {
    pub waypoints: Vec<LocatorBarWaypoint>,
}

impl Packet for LocatorBar {
    const ID: u32 = 341;
}

impl Wire for LocatorBar {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.waypoints, Wire::marshal)?;
        Ok(())
    }
}
