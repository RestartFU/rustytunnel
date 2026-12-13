use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerRegistryCleanup {
    pub removed_containers: Vec<FullContainerName>,
}

impl Packet for ContainerRegistryCleanup {
    const ID: u32 = 317;
}

impl Wire for ContainerRegistryCleanup {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.removed_containers, Wire::marshal)?;
        Ok(())
    }
}
