use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelShapes {
    pub shapes: Vec<VoxelShape>,
    pub name_map: Vec<VoxelShapeNameEntry>,
    pub custom_shape_count: u16,
}

impl Packet for VoxelShapes {
    const ID: u32 = 337;
}

impl Wire for VoxelShapes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.shapes, Wire::marshal)?;
        io.slice(&mut self.name_map, Wire::marshal)?;
        io.u16(&mut self.custom_shape_count)?;
        Ok(())
    }
}
