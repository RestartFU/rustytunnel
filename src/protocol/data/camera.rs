use crate::protocol::*;

pub mod constants {
    pub const SPLINE_TYPE_CATMULL_ROM: &str = "catmullrom";
    pub const SPLINE_TYPE_LINEAR: &str = "linear";

    pub const AIM_ASSIST_TARGET_MODE_ANGLE: i32 = 0;
    pub const AIM_ASSIST_TARGET_MODE_DISTANCE: i32 = 1;
    pub const AUDIO_LISTENER_CAMERA: i32 = 0;
    pub const AUDIO_LISTENER_PLAYER: i32 = 1;
    pub const EASING_TYPE_LINEAR: i32 = 0;
    pub const EASING_TYPE_SPRING: i32 = 1;
    pub const EASING_TYPE_IN_QUAD: i32 = 2;
    pub const EASING_TYPE_OUT_QUAD: i32 = 3;
    pub const EASING_TYPE_IN_OUT_QUAD: i32 = 4;
    pub const EASING_TYPE_IN_CUBIC: i32 = 5;
    pub const EASING_TYPE_OUT_CUBIC: i32 = 6;
    pub const EASING_TYPE_IN_OUT_CUBIC: i32 = 7;
    pub const EASING_TYPE_IN_QUART: i32 = 8;
    pub const EASING_TYPE_OUT_QUART: i32 = 9;
    pub const EASING_TYPE_IN_OUT_QUART: i32 = 10;
    pub const EASING_TYPE_IN_QUINT: i32 = 11;
    pub const EASING_TYPE_OUT_QUINT: i32 = 12;
    pub const EASING_TYPE_IN_OUT_QUINT: i32 = 13;
    pub const EASING_TYPE_IN_SINE: i32 = 14;
    pub const EASING_TYPE_OUT_SINE: i32 = 15;
    pub const EASING_TYPE_IN_OUT_SINE: i32 = 16;
    pub const EASING_TYPE_IN_EXPO: i32 = 17;
    pub const EASING_TYPE_OUT_EXPO: i32 = 18;
    pub const EASING_TYPE_IN_OUT_EXPO: i32 = 19;
    pub const EASING_TYPE_IN_CIRC: i32 = 20;
    pub const EASING_TYPE_OUT_CIRC: i32 = 21;
    pub const EASING_TYPE_IN_OUT_CIRC: i32 = 22;
    pub const EASING_TYPE_IN_BOUNCE: i32 = 23;
    pub const EASING_TYPE_OUT_BOUNCE: i32 = 24;
    pub const EASING_TYPE_IN_OUT_BOUNCE: i32 = 25;
    pub const EASING_TYPE_IN_BACK: i32 = 26;
    pub const EASING_TYPE_OUT_BACK: i32 = 27;
    pub const EASING_TYPE_IN_OUT_BACK: i32 = 28;
    pub const EASING_TYPE_IN_ELASTIC: i32 = 29;
    pub const EASING_TYPE_OUT_ELASTIC: i32 = 30;
    pub const EASING_TYPE_IN_OUT_ELASTIC: i32 = 31;
    pub const EASING_TYPE_INVERSE_LERP: i32 = 32;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraEase {
    pub kind: u8,
    pub duration: f32,
}

impl Wire for CameraEase {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.kind)?;
        io.f32(&mut self.duration)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraInstructionSet {
    pub preset: u32,
    pub ease: Option<CameraEase>,
    pub position: Option<Vec3>,
    pub rotation: Option<Vec2>,
    pub facing: Option<Vec3>,
    pub view_offset: Option<Vec2>,
    pub entity_offset: Option<Vec3>,
    pub default_value: Option<bool>,
    pub ignore_starting_values_component: bool,
}

impl Wire for CameraInstructionSet {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.preset)?;
        io.optional(&mut self.ease, Wire::marshal)?;
        io.optional(&mut self.position, |v, io| io.vec3(v))?;
        io.optional(&mut self.rotation, |v, io| io.vec2(v))?;
        io.optional(&mut self.facing, |v, io| io.vec3(v))?;
        io.optional(&mut self.view_offset, |v, io| io.vec2(v))?;
        io.optional(&mut self.entity_offset, |v, io| io.vec3(v))?;
        io.optional(&mut self.default_value, |v, io| io.bool(v))?;
        io.bool(&mut self.ignore_starting_values_component)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraFadeTimeData {
    pub fade_in_duration: f32,
    pub wait_duration: f32,
    pub fade_out_duration: f32,
}

impl Wire for CameraFadeTimeData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.fade_in_duration)?;
        io.f32(&mut self.wait_duration)?;
        io.f32(&mut self.fade_out_duration)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraInstructionFade {
    pub time_data: Option<CameraFadeTimeData>,
    pub colour: Option<Rgba>,
}

impl Wire for CameraInstructionFade {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.time_data, Wire::marshal)?;
        io.optional(&mut self.colour, |v, io| io.rgb(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraInstructionTarget {
    pub center_offset: Option<Vec3>,
    pub entity_unique_id: i64,
}

impl Wire for CameraInstructionTarget {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.center_offset, |v, io| io.vec3(v))?;
        io.i64(&mut self.entity_unique_id)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraInstructionFieldOfView {
    pub field_of_view: f32,
    pub ease_time: f32,
    pub ease_type: i32,
    pub clear: bool,
}

impl Wire for CameraInstructionFieldOfView {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.field_of_view)?;
        io.f32(&mut self.ease_time)?;
        io.easing_types(&mut self.ease_type)?;
        io.bool(&mut self.clear)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraPreset {
    pub name: String,
    pub parent: String,
    pub pos_x: Option<f32>,
    pub pos_y: Option<f32>,
    pub pos_z: Option<f32>,
    pub rot_x: Option<f32>,
    pub rot_y: Option<f32>,
    pub rotation_speed: Option<f32>,
    pub snap_to_target: Option<bool>,
    pub horizontal_rotation_limit: Option<Vec2>,
    pub vertical_rotation_limit: Option<Vec2>,
    pub continue_targeting: Option<bool>,
    pub tracking_radius: Option<f32>,
    pub view_offset: Option<Vec2>,
    pub entity_offset: Option<Vec3>,
    pub radius: Option<f32>,
    pub min_yaw_limit: Option<f32>,
    pub max_yaw_limit: Option<f32>,
    pub audio_listener: Option<u8>,
    pub player_effects: Option<bool>,
    pub aim_assist: Option<CameraPresetAimAssist>,
    pub control_scheme: Option<u8>,
    pub apply_inherited_starting_rotation: bool,
    pub starting_rotation: Option<Vec2>,
}

impl Wire for CameraPreset {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.string(&mut self.parent)?;
        io.optional(&mut self.pos_x, |v, io| io.f32(v))?;
        io.optional(&mut self.pos_y, |v, io| io.f32(v))?;
        io.optional(&mut self.pos_z, |v, io| io.f32(v))?;
        io.optional(&mut self.rot_x, |v, io| io.f32(v))?;
        io.optional(&mut self.rot_y, |v, io| io.f32(v))?;
        io.optional(&mut self.rotation_speed, |v, io| io.f32(v))?;
        io.optional(&mut self.snap_to_target, |v, io| io.bool(v))?;
        io.optional(&mut self.horizontal_rotation_limit, |v, io| io.vec2(v))?;
        io.optional(&mut self.vertical_rotation_limit, |v, io| io.vec2(v))?;
        io.optional(&mut self.continue_targeting, |v, io| io.bool(v))?;
        io.optional(&mut self.tracking_radius, |v, io| io.f32(v))?;
        io.optional(&mut self.view_offset, |v, io| io.vec2(v))?;
        io.optional(&mut self.entity_offset, |v, io| io.vec3(v))?;
        io.optional(&mut self.radius, |v, io| io.f32(v))?;
        io.optional(&mut self.min_yaw_limit, |v, io| io.f32(v))?;
        io.optional(&mut self.max_yaw_limit, |v, io| io.f32(v))?;
        io.optional(&mut self.audio_listener, |v, io| io.u8(v))?;
        io.optional(&mut self.player_effects, |v, io| io.bool(v))?;
        io.optional(&mut self.aim_assist, Wire::marshal)?;
        io.optional(&mut self.control_scheme, |v, io| io.u8(v))?;
        io.bool(&mut self.apply_inherited_starting_rotation)?;
        io.optional(&mut self.starting_rotation, |v, io| io.vec2(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraPresetAimAssist {
    pub preset: Option<String>,
    pub target_mode: Option<u8>,
    pub angle: Option<Vec2>,
    pub distance: Option<f32>,
}

impl Wire for CameraPresetAimAssist {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.preset, |v, io| io.string(v))?;
        io.optional(&mut self.target_mode, |v, io| io.u8(v))?;
        io.optional(&mut self.angle, |v, io| io.vec2(v))?;
        io.optional(&mut self.distance, |v, io| io.f32(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistCategory {
    pub name: String,
    pub priorities: CameraAimAssistPriorities,
}

impl Wire for CameraAimAssistCategory {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        self.priorities.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistPriorities {
    pub entities: Vec<CameraAimAssistPriority>,
    pub blocks: Vec<CameraAimAssistPriority>,
    pub block_tags: Vec<CameraAimAssistPriority>,
    pub entity_type_families: Vec<CameraAimAssistPriority>,
    pub entity_default: Option<i32>,
    pub block_default: Option<i32>,
}

impl Wire for CameraAimAssistPriorities {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.entities, Wire::marshal)?;
        io.slice(&mut self.blocks, Wire::marshal)?;
        io.slice(&mut self.block_tags, Wire::marshal)?;
        io.slice(&mut self.entity_type_families, Wire::marshal)?;
        io.optional(&mut self.entity_default, |v, io| io.i32(v))?;
        io.optional(&mut self.block_default, |v, io| io.i32(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistPriority {
    pub identifier: String,
    pub priority: i32,
}

impl Wire for CameraAimAssistPriority {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.identifier)?;
        io.i32(&mut self.priority)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistPreset {
    pub identifier: String,
    pub block_exclusions: Vec<String>,
    pub entity_exclusions: Vec<String>,
    pub block_tag_exclusions: Vec<String>,
    pub entity_type_family_exclusions: Vec<String>,
    pub liquid_targets: Vec<String>,
    pub item_settings: Vec<CameraAimAssistItemSettings>,
    pub default_item_settings: Option<String>,
    pub hand_settings: Option<String>,
}

impl Wire for CameraAimAssistPreset {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.identifier)?;
        io.slice(&mut self.block_exclusions, |v, io| io.string(v))?;
        io.slice(&mut self.entity_exclusions, |v, io| io.string(v))?;
        io.slice(&mut self.block_tag_exclusions, |v, io| io.string(v))?;
        io.slice(&mut self.entity_type_family_exclusions, |v, io| {
            io.string(v)
        })?;
        io.slice(&mut self.liquid_targets, |v, io| io.string(v))?;
        io.slice(&mut self.item_settings, Wire::marshal)?;
        io.optional(&mut self.default_item_settings, |v, io| io.string(v))?;
        io.optional(&mut self.hand_settings, |v, io| io.string(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistItemSettings {
    pub item: String,
    pub category: String,
}

impl Wire for CameraAimAssistItemSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.item)?;
        io.string(&mut self.category)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraRotationOption {
    pub value: Vec3,
    pub time: f32,
    pub ease_type: i32,
}

impl Wire for CameraRotationOption {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.value)?;
        io.f32(&mut self.time)?;
        io.easing_types(&mut self.ease_type)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraProgressOption {
    pub value: f32,
    pub time: f32,
    pub ease_type: i32,
}

impl Wire for CameraProgressOption {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.value)?;
        io.f32(&mut self.time)?;
        io.easing_types(&mut self.ease_type)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSplineInstruction {
    pub total_time: f32,
    pub spline_type: u8,
    pub curve: Vec<Vec3>,
    pub progress_key_frames: Vec<CameraProgressOption>,
    pub rotation_options: Vec<CameraRotationOption>,
    pub spline_identifier: String,
    pub load_from_json: bool,
}

impl Wire for CameraSplineInstruction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.total_time)?;
        io.u8(&mut self.spline_type)?;
        io.slice(&mut self.curve, |v, io| io.vec3(v))?;
        io.slice(&mut self.progress_key_frames, Wire::marshal)?;
        io.slice(&mut self.rotation_options, Wire::marshal)?;
        io.string(&mut self.spline_identifier)?;
        io.bool(&mut self.load_from_json)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSplineDefinition {
    pub name: String,
    pub total_time: f32,
    pub spline_type: String,
    pub control_points: Vec<Vec3>,
    pub progress_key_frames: Vec<CameraSplineProgressKeyFrame>,
    pub rotation_key_frames: Vec<CameraSplineRotationKeyFrame>,
}

impl Wire for CameraSplineDefinition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.f32(&mut self.total_time)?;
        io.string(&mut self.spline_type)?;
        io.slice(&mut self.control_points, |v, io| io.vec3(v))?;
        io.slice(&mut self.progress_key_frames, Wire::marshal)?;
        io.slice(&mut self.rotation_key_frames, Wire::marshal)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSplineProgressKeyFrame {
    pub value: f32,
    pub time: f32,
    pub ease_type: Option<i32>,
}

impl Wire for CameraSplineProgressKeyFrame {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.value)?;
        io.f32(&mut self.time)?;
        io.optional_easing_type(&mut self.ease_type)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSplineRotationKeyFrame {
    pub value: Vec3,
    pub time: f32,
    pub ease_type: Option<i32>,
}

impl Wire for CameraSplineRotationKeyFrame {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.value)?;
        io.f32(&mut self.time)?;
        io.optional_easing_type(&mut self.ease_type)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistActorPriorityData {
    pub preset_index: i32,
    pub category_index: i32,
    pub actor_index: i32,
    pub priority: i32,
}

impl Wire for CameraAimAssistActorPriorityData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.preset_index)?;
        io.i32(&mut self.category_index)?;
        io.i32(&mut self.actor_index)?;
        io.i32(&mut self.priority)?;
        Ok(())
    }
}
