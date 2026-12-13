use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyncWorldClocks {
    pub payload_type: u32,
    pub sync_states: Vec<SyncWorldClockStateData>,
    pub clocks: Vec<WorldClockData>,
    pub add_clock_id: u64,
    pub add_time_markers: Vec<TimeMarkerData>,
    pub remove_clock_id: u64,
    pub remove_time_marker_i_ds: Vec<u64>,
}

impl Packet for SyncWorldClocks {
    const ID: u32 = 344;
}

impl Wire for SyncWorldClocks {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.payload_type)?;
        match self.payload_type {
            0 => {
                io.slice(&mut self.sync_states, Wire::marshal)?;
            }
            1 => {
                io.slice(&mut self.clocks, Wire::marshal)?;
            }
            2 => {
                io.var_u64(&mut self.add_clock_id)?;
                io.slice(&mut self.add_time_markers, Wire::marshal)?;
            }
            3 => {
                io.var_u64(&mut self.remove_clock_id)?;
                io.slice(&mut self.remove_time_marker_i_ds, |v, io| io.var_u64(v))?;
            }
            _ => bail!("invalid SyncWorldClocks variant"),
        }
        Ok(())
    }
}
