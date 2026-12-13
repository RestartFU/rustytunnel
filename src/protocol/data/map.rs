use crate::protocol::*;

pub mod constants {
    pub const MAP_DECORATION_TYPE_MARKER_WHITE: i32 = 0;
    pub const MAP_DECORATION_TYPE_MARKER_GREEN: i32 = 1;
    pub const MAP_DECORATION_TYPE_MARKER_RED: i32 = 2;
    pub const MAP_DECORATION_TYPE_MARKER_BLUE: i32 = 3;
    pub const MAP_DECORATION_TYPE_CROSS_WHITE: i32 = 4;
    pub const MAP_DECORATION_TYPE_TRIANGLE_RED: i32 = 5;
    pub const MAP_DECORATION_TYPE_SQUARE_WHITE: i32 = 6;
    pub const MAP_DECORATION_TYPE_MARKER_SIGN: i32 = 7;
    pub const MAP_DECORATION_TYPE_MARKER_PINK: i32 = 8;
    pub const MAP_DECORATION_TYPE_MARKER_ORANGE: i32 = 9;
    pub const MAP_DECORATION_TYPE_MARKER_YELLOW: i32 = 10;
    pub const MAP_DECORATION_TYPE_MARKER_TEAL: i32 = 11;
    pub const MAP_DECORATION_TYPE_TRIANGLE_GREEN: i32 = 12;
    pub const MAP_DECORATION_TYPE_SMALL_SQUARE_WHITE: i32 = 13;
    pub const MAP_DECORATION_TYPE_MANSION: i32 = 14;
    pub const MAP_DECORATION_TYPE_MONUMENT: i32 = 15;
    pub const MAP_DECORATION_TYPE_NO_DRAW: i32 = 16;
    pub const MAP_DECORATION_TYPE_VILLAGE_DESERT: i32 = 17;
    pub const MAP_DECORATION_TYPE_VILLAGE_PLAINS: i32 = 18;
    pub const MAP_DECORATION_TYPE_VILLAGE_SAVANNA: i32 = 19;
    pub const MAP_DECORATION_TYPE_VILLAGE_SNOWY: i32 = 20;
    pub const MAP_DECORATION_TYPE_VILLAGE_TAIGA: i32 = 21;
    pub const MAP_DECORATION_TYPE_JUNGLE_TEMPLE: i32 = 22;
    pub const MAP_DECORATION_TYPE_WITCH_HUT: i32 = 23;
    pub const MAP_DECORATION_TYPE_TRIAL_CHAMBERS: i32 = 24;
    pub const MAP_DECORATION_TYPE_ABANDONED_CAMP: i32 = 25;
    pub const MAP_DECORATION_TYPE_BURIED_ANCIENT_CITY: i32 = 26;
    pub const MAP_DECORATION_TYPE_BURIED_MINESHAFT: i32 = 27;
    pub const MAP_DECORATION_TYPE_DESERT_PYRAMID: i32 = 28;
    pub const MAP_DECORATION_TYPE_WARM_OCEAN_RUINS: i32 = 29;
    pub const MAP_OBJECT_TYPE_ENTITY: i32 = 0;
    pub const MAP_OBJECT_TYPE_BLOCK: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapTrackedObject {
    pub kind: i32,
    pub entity_unique_id: Option<i64>,
    pub block_position: Option<BlockPos>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapDecoration {
    pub kind: u8,
    pub rotation: u8,
    pub x: u8,
    pub y: u8,
    pub label: String,
    pub colour: Rgba,
}

impl Wire for MapDecoration {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.kind)?;
        io.u8(&mut self.rotation)?;
        io.u8(&mut self.x)?;
        io.u8(&mut self.y)?;
        io.string(&mut self.label)?;
        io.be_argb(&mut self.colour)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PixelRequest {
    pub colour: Rgba,
    pub index: u16,
}

impl Wire for PixelRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.rgba(&mut self.colour)?;
        io.u16(&mut self.index)?;
        Ok(())
    }
}

impl Wire for MapTrackedObject {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.kind)?;
        io.optional(&mut self.entity_unique_id, |v, io| io.var_i64(v))?;
        io.optional(&mut self.block_position, |v, io| io.block_pos(v))?;
        ensure!(self.kind == 0 || self.kind == 1, "invalid MapTrackedObject");
        Ok(())
    }
}
