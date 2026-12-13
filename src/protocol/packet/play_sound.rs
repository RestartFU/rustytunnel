use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaySound {
    pub sound_name: String,
    pub position: Vec3,
    pub volume: f32,
    pub pitch: f32,
    pub loop_count: i32,
    pub bypass_listener_range_check: bool,
    pub handle: Option<u64>,
    pub playback_position_seconds: Option<f32>,
    pub start_delay_seconds: Option<f32>,
    pub attach_options: Option<SoundAttachOptions>,
}

impl Packet for PlaySound {
    const ID: u32 = 86;
}

impl Wire for PlaySound {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.sound_name)?;
        io.sound_pos(&mut self.position)?;
        io.f32(&mut self.volume)?;
        io.f32(&mut self.pitch)?;
        io.var_i32(&mut self.loop_count)?;
        io.bool(&mut self.bypass_listener_range_check)?;
        io.optional(&mut self.handle, |v, io| io.u64(v))?;
        io.optional(&mut self.playback_position_seconds, |v, io| io.f32(v))?;
        io.optional(&mut self.start_delay_seconds, |v, io| io.f32(v))?;
        io.optional(&mut self.attach_options, Wire::marshal)?;
        Ok(())
    }
}
