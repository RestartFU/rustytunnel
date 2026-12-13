use crate::protocol::*;

pub mod constants {
    pub const CLIENT_BOUND_DEBUG_RENDERER_CLEAR: i32 = 0;
    pub const CLIENT_BOUND_DEBUG_RENDERER_ADD_CUBE: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDebugRenderer {
    pub kind: u32,
    pub data: Option<DebugMarkerData>,
}

impl Packet for ClientBoundDebugRenderer {
    const ID: u32 = 164;
}

impl Wire for ClientBoundDebugRenderer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.client_bound_debug_renderer_types(&mut self.kind)?;
        io.optional(&mut self.data, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugMarkerData {
    pub text: String,
    pub position: Vec3,
    pub colour: Rgba,
    pub duration: u64,
}

impl Wire for DebugMarkerData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.text)?;
        io.vec3(&mut self.position)?;
        io.be_argb(&mut self.colour)?;
        io.u64(&mut self.duration)?;
        Ok(())
    }
}
