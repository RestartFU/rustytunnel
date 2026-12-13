use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundMapItemData {
    pub map_id: i64,
    pub dimension: u8,
    pub locked_map: bool,
    pub origin: BlockPos,
    pub scale: Option<u8>,
    pub maps_included_in: Option<Vec<i64>>,
    pub tracked_objects: Option<Vec<MapTrackedObject>>,
    pub decorations: Option<Vec<MapDecoration>>,
    pub height: Option<i32>,
    pub width: Option<i32>,
    pub x_offset: Option<i32>,
    pub y_offset: Option<i32>,
    pub pixels: Option<Vec<Rgba>>,
}

impl Packet for ClientBoundMapItemData {
    const ID: u32 = 67;
}

impl Wire for ClientBoundMapItemData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.map_id)?;
        io.u8(&mut self.dimension)?;
        io.bool(&mut self.locked_map)?;
        io.block_pos(&mut self.origin)?;
        io.optional(&mut self.maps_included_in, |v, io| {
            io.slice(v, |x, io| io.var_i64(x))
        })?;
        io.optional(&mut self.scale, |v, io| io.u8(v))?;
        io.optional(&mut self.tracked_objects, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.optional(&mut self.decorations, |v, io| io.slice(v, Wire::marshal))?;
        io.optional(&mut self.width, |v, io| io.var_i32(v))?;
        io.optional(&mut self.height, |v, io| io.var_i32(v))?;
        io.optional(&mut self.x_offset, |v, io| io.var_i32(v))?;
        io.optional(&mut self.y_offset, |v, io| io.var_i32(v))?;
        io.optional(&mut self.pixels, |v, io| io.slice(v, |x, io| io.be_argb(x)))?;
        Ok(())
    }
}
