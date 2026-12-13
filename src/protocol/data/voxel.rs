use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelCells {
    pub x_size: u8,
    pub y_size: u8,
    pub z_size: u8,
    pub storage: Vec<u8>,
}

impl Wire for VoxelCells {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.x_size)?;
        io.u8(&mut self.y_size)?;
        io.u8(&mut self.z_size)?;
        io.slice(&mut self.storage, |v, io| io.u8(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelShapeNameEntry {
    pub name: String,
    pub id: u16,
}

impl Wire for VoxelShapeNameEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.u16(&mut self.id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelShape {
    pub cells: VoxelCells,
    pub x_coordinates: Vec<f32>,
    pub y_coordinates: Vec<f32>,
    pub z_coordinates: Vec<f32>,
}

impl Wire for VoxelShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.cells.marshal(io)?;
        io.slice(&mut self.x_coordinates, |v, io| io.f32(v))?;
        io.slice(&mut self.y_coordinates, |v, io| io.f32(v))?;
        io.slice(&mut self.z_coordinates, |v, io| io.f32(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelShapesData {
    pub shapes: Vec<VoxelShape>,
    pub name_map: Vec<VoxelShapeNameEntry>,
    pub custom_shape_count: u16,
}
