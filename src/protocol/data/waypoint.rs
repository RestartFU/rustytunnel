use crate::protocol::*;

pub mod constants {
    pub const WAYPOINT_ACTION_NONE: i32 = 0;
    pub const WAYPOINT_ACTION_ADD: i32 = 1;
    pub const WAYPOINT_ACTION_REMOVE: i32 = 2;
    pub const WAYPOINT_ACTION_UPDATE: i32 = 3;
    pub const WAYPOINT_UPDATE_FLAG_VISIBLE: i32 = 1;
    pub const WAYPOINT_UPDATE_FLAG_POSITION: i32 = 2;
    pub const WAYPOINT_UPDATE_FLAG_TEXTURE_ID: i32 = 4;
    pub const WAYPOINT_UPDATE_FLAG_COLOUR: i32 = 8;
    pub const WAYPOINT_UPDATE_FLAG_CLIENT_POSITION_AUTHORITY: i32 = 16;
    pub const WAYPOINT_UPDATE_FLAG_ACTOR_UNIQUE_ID: i32 = 32;
    pub const WAYPOINT_TEXTURE_SQUARE: i32 = 2;
    pub const WAYPOINT_TEXTURE_CIRCLE: i32 = 3;
    pub const WAYPOINT_TEXTURE_SMALL_SQUARE: i32 = 4;
    pub const WAYPOINT_TEXTURE_SMALL_STAR: i32 = 5;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocatorBarWaypoint {
    pub group_handle: Uuid,
    pub waypoint: Waypoint,
    pub action: u8,
}

impl Wire for LocatorBarWaypoint {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.group_handle)?;
        self.waypoint.marshal(io)?;
        io.u8(&mut self.action)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaypointWorldPosition {
    pub position: Vec3,
    pub dimension_id: i32,
}

impl Wire for WaypointWorldPosition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.dimension_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waypoint {
    pub update_flag: u32,
    pub visible: Option<bool>,
    pub world_position: Option<WaypointWorldPosition>,
    pub texture_path: Option<String>,
    pub icon_size: Option<Vec2>,
    pub colour: Option<i32>,
    pub client_position_authority: Option<bool>,
    pub actor_unique_id: Option<i64>,
}

impl Wire for Waypoint {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.update_flag)?;
        io.optional(&mut self.visible, |v, io| io.bool(v))?;
        io.optional(&mut self.world_position, Wire::marshal)?;
        io.optional(&mut self.texture_path, |v, io| io.string(v))?;
        io.optional(&mut self.icon_size, |v, io| io.vec2(v))?;
        io.optional(&mut self.colour, |v, io| io.i32(v))?;
        io.optional(&mut self.client_position_authority, |v, io| io.bool(v))?;
        io.optional(&mut self.actor_unique_id, |v, io| io.var_i64(v))?;
        Ok(())
    }
}
