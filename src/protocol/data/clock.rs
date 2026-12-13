use crate::protocol::*;

pub mod constants {
    pub const CLOCK_PAYLOAD_TYPE_SYNC_STATE: i32 = 0;
    pub const CLOCK_PAYLOAD_TYPE_INITIALIZE_REGISTRY: i32 = 1;
    pub const CLOCK_PAYLOAD_TYPE_ADD_TIME_MARKER: i32 = 2;
    pub const CLOCK_PAYLOAD_TYPE_REMOVE_TIME_MARKER: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyncWorldClockStateData {
    pub clock_id: u64,
    pub time: i32,
    pub paused: bool,
}

impl Wire for SyncWorldClockStateData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.clock_id)?;
        io.var_i32(&mut self.time)?;
        io.bool(&mut self.paused)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimeMarkerData {
    pub id: u64,
    pub name: String,
    pub time: i32,
    pub period: Option<i32>,
}

impl Wire for TimeMarkerData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.id)?;
        io.string(&mut self.name)?;
        io.var_i32(&mut self.time)?;
        io.optional(&mut self.period, |v, io| io.i32(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldClockData {
    pub id: u64,
    pub name: String,
    pub time: i32,
    pub paused: bool,
    pub time_markers: Vec<TimeMarkerData>,
}

impl Wire for WorldClockData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.id)?;
        io.string(&mut self.name)?;
        io.var_i32(&mut self.time)?;
        io.bool(&mut self.paused)?;
        io.slice(&mut self.time_markers, Wire::marshal)?;
        Ok(())
    }
}
