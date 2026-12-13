use super::*;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AbilityData {
    pub entity_unique_id: i64,
    pub player_permissions: u8,
    pub command_permissions: u8,
    pub layers: Vec<AbilityLayer>,
}
impl Wire for AbilityData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.u8(&mut self.player_permissions)?;
        io.u8(&mut self.command_permissions)?;
        io.slice(&mut self.layers, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AbilityLayer {
    pub kind: u16,
    pub abilities: u32,
    pub values: u32,
    pub fly_speed: f32,
    pub vertical_fly_speed: f32,
    pub walk_speed: f32,
}
impl Wire for AbilityLayer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u16(&mut self.kind)?;
        io.u32(&mut self.abilities)?;
        io.u32(&mut self.values)?;
        io.f32(&mut self.fly_speed)?;
        io.f32(&mut self.vertical_fly_speed)?;
        io.f32(&mut self.walk_speed)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeValue {
    pub name: String,
    pub value: f32,
    pub max: f32,
    pub min: f32,
}
impl Wire for AttributeValue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.f32(&mut self.min)?;
        io.f32(&mut self.value)?;
        io.f32(&mut self.max)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attribute {
    pub attribute_value: AttributeValue,
    pub default_min: f32,
    pub default_max: f32,
    pub default_value: f32,
    pub modifiers: Vec<AttributeModifier>,
}
impl Wire for Attribute {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.attribute_value.min)?;
        io.f32(&mut self.attribute_value.max)?;
        io.f32(&mut self.attribute_value.value)?;
        io.f32(&mut self.default_min)?;
        io.f32(&mut self.default_max)?;
        io.f32(&mut self.default_value)?;
        io.string(&mut self.attribute_value.name)?;
        io.slice(&mut self.modifiers, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeModifier {
    pub id: String,
    pub name: String,
    pub amount: f32,
    pub operation: i32,
    pub operand: i32,
    pub serializable: bool,
}
impl Wire for AttributeModifier {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.id)?;
        io.string(&mut self.name)?;
        io.f32(&mut self.amount)?;
        io.i32(&mut self.operation)?;
        io.i32(&mut self.operand)?;
        io.bool(&mut self.serializable)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeData {
    pub kind: u32,
    pub bool_value: bool,
    pub bool_operation: i32,
    pub float_value: f32,
    pub float_operation: i32,
    pub float_constraint_min: Option<f32>,
    pub float_constraint_max: Option<f32>,
    pub colour_value: Rgba,
    pub colour_operation: i32,
    pub string_value: String,
    pub string_operation: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoiseAlignment {
    pub kind: u8,
    pub value: u32,
}
impl Wire for NoiseAlignment {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.kind)?;
        io.var_u32(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeTransitionSettings {
    pub total_transition_ticks: u32,
    pub current_transition_ticks: u32,
    pub ease_type: i32,
    pub clock_name: String,
}
impl Wire for AttributeTransitionSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.total_transition_ticks)?;
        io.var_u32(&mut self.current_transition_ticks)?;
        io.var_i32(&mut self.ease_type)?;
        io.string(&mut self.clock_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeNoiseTransitionSettings {
    pub total_transition_ticks: u32,
    pub current_transition_ticks: u32,
    pub ease_type: i32,
    pub clock_name: String,
    pub local_transition_ticks: u32,
    pub noise_name: String,
    pub noise_alignment: NoiseAlignment,
}
impl Wire for AttributeNoiseTransitionSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.total_transition_ticks)?;
        io.var_u32(&mut self.current_transition_ticks)?;
        io.var_i32(&mut self.ease_type)?;
        io.string(&mut self.clock_name)?;
        io.var_u32(&mut self.local_transition_ticks)?;
        io.string(&mut self.noise_name)?;
        self.noise_alignment.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvironmentAttributeData {
    pub attribute_name: String,
    pub payload_type: u32,
    pub attribute: AttributeData,
    pub from_attribute: AttributeData,
    pub to_attribute: AttributeData,
    pub transition_settings: AttributeTransitionSettings,
    pub noise_transition_settings: AttributeNoiseTransitionSettings,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeLayerSettings {
    pub priority: i32,
    pub float_weight: f32,
    pub enabled: bool,
    pub transitions_paused: bool,
}
impl Wire for AttributeLayerSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.priority)?;
        io.f32(&mut self.float_weight)?;
        io.bool(&mut self.enabled)?;
        io.bool(&mut self.transitions_paused)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeLayerData {
    pub name: String,
    pub dimension_id: i32,
    pub settings: AttributeLayerSettings,
    pub environment_attributes: Vec<EnvironmentAttributeData>,
}
impl Wire for AttributeLayerData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.var_i32(&mut self.dimension_id)?;
        self.settings.marshal(io)?;
        io.slice(&mut self.environment_attributes, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioContentRegistrationEntry {
    pub audio_content_id: String,
    pub shared_metadata: String,
    pub server_content: String,
    pub playback_content: String,
}
impl Wire for AudioContentRegistrationEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.audio_content_id)?;
        io.string(&mut self.shared_metadata)?;
        io.string(&mut self.server_content)?;
        io.string(&mut self.playback_content)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MusicPlaybackFailureEntry {
    pub state: u8,
    pub description: String,
}
impl Wire for MusicPlaybackFailureEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.music_playback_state(&mut self.state)?;
        io.string(&mut self.description)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeDefinition {
    pub name_index: i16,
    pub biome_id: i16,
    pub temperature: f32,
    pub downfall: f32,
    pub foliage_snow: f32,
    pub depth: f32,
    pub scale: f32,
    pub map_water_colour: i32,
    pub rain: bool,
    pub tags: Option<Vec<u16>>,
    pub chunk_generation: Option<BiomeChunkGeneration>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeChunkGeneration {
    pub climate: Option<BiomeClimate>,
    pub consolidated_features: Option<Vec<BiomeConsolidatedFeature>>,
    pub mountain_parameters: Option<BiomeMountainParameters>,
    pub surface_material_adjustments: Option<Vec<BiomeElementData>>,
    pub surface_materials: Option<BiomeSurfaceMaterial>,
    pub has_default_overworld_surface: bool,
    pub has_swamp_surface: bool,
    pub has_frozen_ocean_surface: bool,
    pub has_end_surface: bool,
    pub mesa_surface: Option<BiomeMesaSurface>,
    pub capped_surface: Option<BiomeCappedSurface>,
    pub overworld_rules: Option<BiomeOverworldRules>,
    pub multi_noise_rules: Option<BiomeMultiNoiseRules>,
    pub legacy_rules: Option<Vec<BiomeConditionalTransformation>>,
    pub replacements_data: Option<Vec<BiomeReplacementData>>,
    pub village_type: Option<u8>,
    pub surface_builder: Option<BiomeSurfaceBuilder>,
    pub subsurface_builder: Option<BiomeSurfaceBuilder>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeClimate {
    pub temperature: f32,
    pub downfall: f32,
    pub snow_accumulation_min: f32,
    pub snow_accumulation_max: f32,
}
impl Wire for BiomeClimate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.temperature)?;
        io.f32(&mut self.downfall)?;
        io.f32(&mut self.snow_accumulation_min)?;
        io.f32(&mut self.snow_accumulation_max)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeConsolidatedFeature {
    pub scatter: BiomeScatterParameter,
    pub feature: i16,
    pub identifier: i16,
    pub pass: i16,
    pub can_use_internal: bool,
}
impl Wire for BiomeConsolidatedFeature {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.scatter.marshal(io)?;
        io.i16(&mut self.feature)?;
        io.i16(&mut self.identifier)?;
        io.i16(&mut self.pass)?;
        io.bool(&mut self.can_use_internal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeScatterParameter {
    pub coordinates: Vec<BiomeCoordinate>,
    pub evaluation_order: i32,
    pub chance_percent_type: i32,
    pub chance_percent: i16,
    pub chance_numerator: i32,
    pub chance_denominator: i32,
    pub iterations_type: i32,
    pub iterations: i16,
}
impl Wire for BiomeScatterParameter {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.coordinates, Wire::marshal)?;
        io.var_i32(&mut self.evaluation_order)?;
        io.var_i32(&mut self.chance_percent_type)?;
        io.i16(&mut self.chance_percent)?;
        io.i32(&mut self.chance_numerator)?;
        io.i32(&mut self.chance_denominator)?;
        io.var_i32(&mut self.iterations_type)?;
        io.i16(&mut self.iterations)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeCoordinate {
    pub min_value_type: i32,
    pub min_value: i16,
    pub max_value_type: i32,
    pub max_value: i16,
    pub grid_offset: u32,
    pub grid_step_size: u32,
    pub distribution: i32,
}
impl Wire for BiomeCoordinate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.min_value_type)?;
        io.i16(&mut self.min_value)?;
        io.var_i32(&mut self.max_value_type)?;
        io.i16(&mut self.max_value)?;
        io.u32(&mut self.grid_offset)?;
        io.u32(&mut self.grid_step_size)?;
        io.var_i32(&mut self.distribution)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeMountainParameters {
    pub steep_block: i32,
    pub north_slopes: bool,
    pub south_slopes: bool,
    pub west_slopes: bool,
    pub east_slopes: bool,
    pub top_slide_enabled: bool,
}
impl Wire for BiomeMountainParameters {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.steep_block)?;
        io.bool(&mut self.north_slopes)?;
        io.bool(&mut self.south_slopes)?;
        io.bool(&mut self.west_slopes)?;
        io.bool(&mut self.east_slopes)?;
        io.bool(&mut self.top_slide_enabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeElementData {
    pub noise_frequency_scale: f32,
    pub noise_lower_bound: f32,
    pub noise_upper_bound: f32,
    pub height_min_type: i32,
    pub height_min: i16,
    pub height_max_type: i32,
    pub height_max: i16,
    pub adjusted_materials: BiomeSurfaceMaterial,
}
impl Wire for BiomeElementData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.noise_frequency_scale)?;
        io.f32(&mut self.noise_lower_bound)?;
        io.f32(&mut self.noise_upper_bound)?;
        io.var_i32(&mut self.height_min_type)?;
        io.i16(&mut self.height_min)?;
        io.var_i32(&mut self.height_max_type)?;
        io.i16(&mut self.height_max)?;
        self.adjusted_materials.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeSurfaceMaterial {
    pub top_block: i32,
    pub mid_block: i32,
    pub sea_floor_block: i32,
    pub foundation_block: i32,
    pub sea_block: i32,
    pub sea_floor_depth: i32,
}
impl Wire for BiomeSurfaceMaterial {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.top_block)?;
        io.i32(&mut self.mid_block)?;
        io.i32(&mut self.sea_floor_block)?;
        io.i32(&mut self.foundation_block)?;
        io.i32(&mut self.sea_block)?;
        io.i32(&mut self.sea_floor_depth)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeSurfaceBuilder {
    pub surface_materials: Option<BiomeSurfaceMaterial>,
    pub has_default_overworld_surface: bool,
    pub has_swamp_surface: bool,
    pub has_frozen_ocean_surface: bool,
    pub has_end_surface: bool,
    pub mesa_surface: Option<BiomeMesaSurface>,
    pub capped_surface: Option<BiomeCappedSurface>,
    pub noise_gradient_surface: Option<BiomeNoiseGradientSurface>,
}
impl Wire for BiomeSurfaceBuilder {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.surface_materials, Wire::marshal)?;
        io.bool(&mut self.has_default_overworld_surface)?;
        io.bool(&mut self.has_swamp_surface)?;
        io.bool(&mut self.has_frozen_ocean_surface)?;
        io.bool(&mut self.has_end_surface)?;
        io.optional(&mut self.mesa_surface, Wire::marshal)?;
        io.optional(&mut self.capped_surface, Wire::marshal)?;
        io.optional(&mut self.noise_gradient_surface, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeNoiseGradientSurface {
    pub non_replaceable_blocks: Vec<u32>,
    pub gradient_blocks: Vec<NoiseBlockSpecifier>,
    pub noise: NoiseDescriptor,
}
impl Wire for BiomeNoiseGradientSurface {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.non_replaceable_blocks, |v, io| io.u32(v))?;
        io.slice(&mut self.gradient_blocks, Wire::marshal)?;
        self.noise.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatRange {
    pub min: f32,
    pub max: f32,
}
impl Wire for FloatRange {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.min)?;
        io.f32(&mut self.max)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoiseBlockSpecifier {
    pub noise: String,
    pub threshold: f32,
    pub range: FloatRange,
    pub block: u32,
}
impl Wire for NoiseBlockSpecifier {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.noise)?;
        io.f32(&mut self.threshold)?;
        self.range.marshal(io)?;
        io.u32(&mut self.block)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoiseDescriptor {
    pub name: String,
    pub first_octave: i32,
    pub amplitudes: Vec<f32>,
}
impl Wire for NoiseDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.i32(&mut self.first_octave)?;
        io.slice(&mut self.amplitudes, |v, io| io.f32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeMesaSurface {
    pub clay_material: u32,
    pub hard_clay_material: u32,
    pub bryce_pillars: bool,
    pub has_forest: bool,
}
impl Wire for BiomeMesaSurface {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.clay_material)?;
        io.u32(&mut self.hard_clay_material)?;
        io.bool(&mut self.bryce_pillars)?;
        io.bool(&mut self.has_forest)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeCappedSurface {
    pub floor_blocks: Vec<i32>,
    pub ceiling_blocks: Vec<i32>,
    pub sea_block: Option<u32>,
    pub foundation_block: Option<u32>,
    pub beach_block: Option<u32>,
}
impl Wire for BiomeCappedSurface {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.floor_blocks, |v, io| io.i32(v))?;
        io.slice(&mut self.ceiling_blocks, |v, io| io.i32(v))?;
        io.optional(&mut self.sea_block, |v, io| io.u32(v))?;
        io.optional(&mut self.foundation_block, |v, io| io.u32(v))?;
        io.optional(&mut self.beach_block, |v, io| io.u32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeOverworldRules {
    pub hills_transformations: Vec<BiomeWeight>,
    pub mutate_transformations: Vec<BiomeWeight>,
    pub river_transformations: Vec<BiomeWeight>,
    pub shore_transformations: Vec<BiomeWeight>,
    pub pre_hills_edge_transformations: Vec<BiomeConditionalTransformation>,
    pub post_shore_edge_transformations: Vec<BiomeConditionalTransformation>,
    pub climate_transformations: Vec<BiomeTemperatureWeight>,
}
impl Wire for BiomeOverworldRules {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.hills_transformations, Wire::marshal)?;
        io.slice(&mut self.mutate_transformations, Wire::marshal)?;
        io.slice(&mut self.river_transformations, Wire::marshal)?;
        io.slice(&mut self.shore_transformations, Wire::marshal)?;
        io.slice(&mut self.pre_hills_edge_transformations, Wire::marshal)?;
        io.slice(&mut self.post_shore_edge_transformations, Wire::marshal)?;
        io.slice(&mut self.climate_transformations, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeMultiNoiseRules {
    pub temperature: f32,
    pub humidity: f32,
    pub altitude: f32,
    pub weirdness: f32,
    pub weight: f32,
}
impl Wire for BiomeMultiNoiseRules {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.temperature)?;
        io.f32(&mut self.humidity)?;
        io.f32(&mut self.altitude)?;
        io.f32(&mut self.weirdness)?;
        io.f32(&mut self.weight)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeConditionalTransformation {
    pub weighted_biomes: Vec<BiomeWeight>,
    pub condition_json: i16,
    pub min_passing_neighbours: u32,
}
impl Wire for BiomeConditionalTransformation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.weighted_biomes, Wire::marshal)?;
        io.i16(&mut self.condition_json)?;
        io.u32(&mut self.min_passing_neighbours)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeWeight {
    pub biome: i16,
    pub weight: u32,
}
impl Wire for BiomeWeight {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.biome)?;
        io.u32(&mut self.weight)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeTemperatureWeight {
    pub temperature: i32,
    pub weight: u32,
}
impl Wire for BiomeTemperatureWeight {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.temperature)?;
        io.u32(&mut self.weight)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeReplacementData {
    pub biome: i16,
    pub dimension: i16,
    pub target_biomes: Vec<i16>,
    pub amount: f32,
    pub noise_frequency_scale: f32,
    pub replacement_index: u32,
}
impl Wire for BiomeReplacementData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.biome)?;
        io.i16(&mut self.dimension)?;
        io.slice(&mut self.target_biomes, |v, io| io.i16(v))?;
        io.f32(&mut self.amount)?;
        io.f32(&mut self.noise_frequency_scale)?;
        io.u32(&mut self.replacement_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheBlob {
    pub hash: u64,
    pub payload: Vec<u8>,
}
impl Wire for CacheBlob {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u64(&mut self.hash)?;
        io.byte_slice(&mut self.payload)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockEntry {
    pub name: String,
    pub properties: Compound,
}
impl Wire for BlockEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.nbt(&mut self.properties)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockChangeEntry {
    pub block_pos: BlockPos,
    pub block_runtime_id: u32,
    pub flags: u32,
    pub synced_update_entity_unique_id: u64,
    pub synced_update_type: u32,
}
impl Wire for BlockChangeEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.block_pos)?;
        io.var_u32(&mut self.block_runtime_id)?;
        io.var_u32(&mut self.flags)?;
        io.var_u64(&mut self.synced_update_entity_unique_id)?;
        io.var_u32(&mut self.synced_update_type)?;
        Ok(())
    }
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignedChat {
    pub key_id: String,
    pub sender_id: String,
    pub message_id: String,
    pub scan_text: String,
    pub redacted_text: String,
    pub author_name: String,
    pub signature: String,
}
impl Wire for SignedChat {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.key_id)?;
        io.string(&mut self.sender_id)?;
        io.string(&mut self.message_id)?;
        io.string(&mut self.scan_text)?;
        io.string(&mut self.redacted_text)?;
        io.string(&mut self.author_name)?;
        io.string(&mut self.signature)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatFormatting {
    pub name_prefix: Option<String>,
    pub name_postfix: Option<String>,
    pub message_prefix: Option<String>,
    pub message_postfix: Option<String>,
}
impl Wire for ChatFormatting {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.name_prefix, |v, io| io.string(v))?;
        io.optional(&mut self.name_postfix, |v, io| io.string(v))?;
        io.optional(&mut self.message_prefix, |v, io| io.string(v))?;
        io.optional(&mut self.message_postfix, |v, io| io.string(v))?;
        Ok(())
    }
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Command {
    pub name: String,
    pub description: String,
    pub flags: u16,
    pub permission_level: u8,
    pub aliases_offset: u32,
    pub chained_subcommand_offsets: Vec<u32>,
    pub overloads: Vec<CommandOverload>,
}
impl Wire for Command {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.string(&mut self.description)?;
        io.u16(&mut self.flags)?;
        io.command_permission_levels(&mut self.permission_level)?;
        io.u32(&mut self.aliases_offset)?;
        io.slice(&mut self.chained_subcommand_offsets, |v, io| io.u32(v))?;
        io.slice(&mut self.overloads, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOverload {
    pub chaining: bool,
    pub parameters: Vec<CommandParameter>,
}
impl Wire for CommandOverload {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.chaining)?;
        io.slice(&mut self.parameters, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandParameter {
    pub name: String,
    pub kind: u32,
    pub optional: bool,
    pub options: u8,
}
impl Wire for CommandParameter {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.u32(&mut self.kind)?;
        io.bool(&mut self.optional)?;
        io.u8(&mut self.options)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandEnum {
    pub kind: String,
    pub value_indices: Vec<u32>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandEnumContext {
    pub enum_values: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainedSubcommand {
    pub name: String,
    pub values: Vec<ChainedSubcommandValue>,
}
impl Wire for ChainedSubcommand {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.slice(&mut self.values, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainedSubcommandValue {
    pub index: u32,
    pub value: u32,
}
impl Wire for ChainedSubcommandValue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.index)?;
        io.var_u32(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicEnum {
    pub kind: String,
    pub values: Vec<String>,
}
impl Wire for DynamicEnum {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.kind)?;
        io.slice(&mut self.values, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandEnumConstraint {
    pub enum_value_index: u32,
    pub enum_index: u32,
    pub constraints: Vec<u8>,
}
impl Wire for CommandEnumConstraint {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.enum_value_index)?;
        io.u32(&mut self.enum_index)?;
        io.byte_slice(&mut self.constraints)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOrigin {
    pub origin: u32,
    pub uuid: Uuid,
    pub request_id: String,
    pub player_unique_id: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOutputMessage {
    pub success: bool,
    pub message: String,
    pub parameters: Vec<String>,
    pub raw_message: Option<String>,
}
impl Wire for CommandOutputMessage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.message)?;
        io.bool(&mut self.success)?;
        io.slice(&mut self.parameters, |v, io| io.string(v))?;
        io.optional(&mut self.raw_message, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FullContainerName {
    pub container_id: u8,
    pub dynamic_container_id: Option<u32>,
}
impl Wire for FullContainerName {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.container_id)?;
        io.optional(&mut self.dynamic_container_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreativeGroup {
    pub category: u8,
    pub name: String,
    pub icon: ItemStack,
}
impl Wire for CreativeGroup {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.category)?;
        io.string(&mut self.name)?;
        self.icon.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreativeItem {
    pub creative_item_network_id: u32,
    pub item: ItemStack,
    pub group_index: u32,
}
impl Wire for CreativeItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.creative_item_network_id)?;
        self.item.marshal(io)?;
        io.var_u32(&mut self.group_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreChangeEntry {
    pub change_type: u32,
    pub update: DataStoreUpdate,
    pub change: DataStoreChange,
    pub removal: DataStoreRemoval,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreValue {
    pub control_type: u32,
    pub double_value: f64,
    pub bool_value: bool,
    pub string_value: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreUpdate {
    pub variable_name: String,
    pub value: DataStoreValue,
    pub update_count: u32,
}
impl Wire for DataStoreUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.variable_name)?;
        self.value.marshal(io)?;
        io.u32(&mut self.update_count)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreChange {
    pub variable_name: String,
    pub update_count: u32,
    pub new_value: DataStoreValue,
}
impl Wire for DataStoreChange {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.variable_name)?;
        io.u32(&mut self.update_count)?;
        self.new_value.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreRemoval {
    pub variable_name: String,
}
impl Wire for DataStoreRemoval {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.variable_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationSharedResourceURI {
    pub button_name: String,
    pub link_uri: String,
}
impl Wire for EducationSharedResourceURI {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.button_name)?;
        io.string(&mut self.link_uri)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationAgentCapabilities {
    pub can_modify_blocks: Option<bool>,
}
impl Wire for EducationAgentCapabilities {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.can_modify_blocks, |v, io| io.bool(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationExternalLinkSettings {
    pub url: String,
    pub display_name: String,
}
impl Wire for EducationExternalLinkSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.url)?;
        io.string(&mut self.display_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnchantmentOption {
    pub cost: u8,
    pub enchantments: ItemEnchantments,
    pub name: String,
    pub recipe_network_id: u32,
}
impl Wire for EnchantmentOption {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.cost)?;
        self.enchantments.marshal(io)?;
        io.string(&mut self.name)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemEnchantments {
    pub slot: i32,
    pub enchantments: [Vec<EnchantmentInstance>; 3],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnchantmentInstance {
    pub kind: u8,
    pub level: u8,
}
impl Wire for EnchantmentInstance {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.kind)?;
        io.u8(&mut self.level)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityLink {
    pub ridden_entity_unique_id: i64,
    pub rider_entity_unique_id: i64,
    pub kind: u8,
    pub immediate: bool,
    pub rider_initiated: bool,
    pub vehicle_angular_velocity: f32,
}
impl Wire for EntityLink {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.ridden_entity_unique_id)?;
        io.var_i64(&mut self.rider_entity_unique_id)?;
        io.u8(&mut self.kind)?;
        io.bool(&mut self.immediate)?;
        io.bool(&mut self.rider_initiated)?;
        io.f32(&mut self.vehicle_angular_velocity)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PassengerOfBlockData {
    pub block_position: BlockPos,
    pub offset: Vec3,
    pub rotation: f32,
    pub rotation_limit: f32,
    pub emote_type: u8,
    pub block_type: u64,
    pub pack_uuid: Uuid,
}
impl Wire for PassengerOfBlockData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.block_position)?;
        io.vec3(&mut self.offset)?;
        io.f32(&mut self.rotation)?;
        io.f32(&mut self.rotation_limit)?;
        io.u8(&mut self.emote_type)?;
        io.u64(&mut self.block_type)?;
        io.uuid(&mut self.pack_uuid)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityProperties {
    pub integer_properties: Vec<IntegerEntityProperty>,
    pub float_properties: Vec<FloatEntityProperty>,
}
impl Wire for EntityProperties {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.integer_properties, Wire::marshal)?;
        io.slice(&mut self.float_properties, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntegerEntityProperty {
    pub index: u32,
    pub value: i32,
}
impl Wire for IntegerEntityProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.index)?;
        io.var_i32(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatEntityProperty {
    pub index: u32,
    pub value: f32,
}
impl Wire for FloatEntityProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.index)?;
        io.f32(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AchievementAwardedEvent {
    pub achievement_id: u8,
}
impl Wire for AchievementAwardedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.achievement_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityInteractEvent {
    pub interacted_entity_id: i64,
    pub interaction_type: u8,
    pub interaction_entity_type: i32,
    pub entity_variant: i32,
    pub entity_colour: u8,
}
impl Wire for EntityInteractEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.interacted_entity_id)?;
        io.u8(&mut self.interaction_type)?;
        io.var_i32(&mut self.interaction_entity_type)?;
        io.var_i32(&mut self.entity_variant)?;
        io.u8(&mut self.entity_colour)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortalBuiltEvent {
    pub dimension_id: i32,
}
impl Wire for PortalBuiltEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.dimension_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortalUsedEvent {
    pub from_dimension_id: i32,
    pub to_dimension_id: i32,
}
impl Wire for PortalUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.from_dimension_id)?;
        io.var_i32(&mut self.to_dimension_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobKilledEvent {
    pub killer_entity_unique_id: i64,
    pub victim_entity_unique_id: i64,
    pub killer_entity_type: i32,
    pub entity_damage_cause: i32,
    pub villager_trade_tier: i32,
    pub villager_display_name: String,
}
impl Wire for MobKilledEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.killer_entity_unique_id)?;
        io.var_i64(&mut self.victim_entity_unique_id)?;
        io.var_i32(&mut self.killer_entity_type)?;
        io.var_i32(&mut self.entity_damage_cause)?;
        io.var_i32(&mut self.villager_trade_tier)?;
        io.string(&mut self.villager_display_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CauldronUsedEvent {
    pub colour: u32,
    pub potion_id: i16,
    pub fill_level: i16,
}
impl Wire for CauldronUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.colour)?;
        io.i16(&mut self.potion_id)?;
        io.i16(&mut self.fill_level)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerDiedEvent {
    pub attacker_entity_id: i32,
    pub attacker_variant: i32,
    pub entity_damage_cause: i32,
    pub in_raid: bool,
}
impl Wire for PlayerDiedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.attacker_entity_id)?;
        io.var_i32(&mut self.attacker_variant)?;
        io.var_i32(&mut self.entity_damage_cause)?;
        io.bool(&mut self.in_raid)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossKilledEvent {
    pub boss_entity_unique_id: i64,
    pub player_party_size: i32,
    pub interaction_entity_type: i32,
}
impl Wire for BossKilledEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.boss_entity_unique_id)?;
        io.var_i32(&mut self.player_party_size)?;
        io.var_i32(&mut self.interaction_entity_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCommandEvent {
    pub agent_result: i32,
    pub data_value: i32,
    pub command: String,
    pub data_key: String,
    pub output: String,
}
impl Wire for AgentCommandEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.agent_result)?;
        io.var_i32(&mut self.data_value)?;
        io.string(&mut self.command)?;
        io.string(&mut self.data_key)?;
        io.string(&mut self.output)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCreatedEvent {}
impl Wire for AgentCreatedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatternRemovedEvent {}
impl Wire for PatternRemovedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlashCommandExecutedEvent {
    pub success_count: i32,
    pub message_count: i32,
    pub command_name: String,
    pub output_messages: String,
}
impl Wire for SlashCommandExecutedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.success_count)?;
        io.var_i32(&mut self.message_count)?;
        io.string(&mut self.command_name)?;
        io.string(&mut self.output_messages)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FishBucketedEvent {}
impl Wire for FishBucketedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobBornEvent {
    pub entity_type: i32,
    pub variant: i32,
    pub colour: u8,
}
impl Wire for MobBornEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.entity_type)?;
        io.var_i32(&mut self.variant)?;
        io.u8(&mut self.colour)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PetDiedEvent {}
impl Wire for PetDiedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CauldronInteractEvent {
    pub block_interaction_type: u8,
    pub item_id: i16,
}
impl Wire for CauldronInteractEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.block_interaction_type)?;
        io.i16(&mut self.item_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComposterInteractEvent {
    pub block_interaction_type: u8,
    pub item_id: i16,
}
impl Wire for ComposterInteractEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.block_interaction_type)?;
        io.i16(&mut self.item_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BellUsedEvent {
    pub item_id: i16,
}
impl Wire for BellUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.item_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityDefinitionTriggerEvent {
    pub event_name: String,
}
impl Wire for EntityDefinitionTriggerEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.event_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaidUpdateEvent {
    pub current_raid_wave: i32,
    pub total_raid_waves: i32,
    pub won_raid: bool,
}
impl Wire for RaidUpdateEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.current_raid_wave)?;
        io.var_i32(&mut self.total_raid_waves)?;
        io.bool(&mut self.won_raid)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementAnomalyEvent {}
impl Wire for MovementAnomalyEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementCorrectedEvent {}
impl Wire for MovementCorrectedEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtractHoneyEvent {}
impl Wire for ExtractHoneyEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetBlockHitEvent {
    pub redstone_level: i32,
}
impl Wire for TargetBlockHitEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.redstone_level)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PiglinBarterEvent {
    pub item_id: i32,
    pub was_targeting_bartering_player: bool,
}
impl Wire for PiglinBarterEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.item_id)?;
        io.bool(&mut self.was_targeting_bartering_player)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaxedOrUnwaxedCopperEvent {
    pub copper_block_id: i32,
}
impl Wire for WaxedOrUnwaxedCopperEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.copper_block_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilderRuntimeActionEvent {
    pub action: String,
}
impl Wire for CodeBuilderRuntimeActionEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.action)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilderScoreboardEvent {
    pub objective_name: String,
    pub score: i32,
}
impl Wire for CodeBuilderScoreboardEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.objective_name)?;
        io.var_i32(&mut self.score)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StriderRiddenInLavaInOverworldEvent {}
impl Wire for StriderRiddenInLavaInOverworldEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SneakCloseToSculkSensorEvent {}
impl Wire for SneakCloseToSculkSensorEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarefulRestorationEvent {}
impl Wire for CarefulRestorationEvent {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemUsedEvent {
    pub item_id: i16,
    pub item_aux: i32,
    pub use_method: i32,
    pub use_count: i32,
}
impl Wire for ItemUsedEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.item_id)?;
        io.i32(&mut self.item_aux)?;
        io.i32(&mut self.use_method)?;
        io.i32(&mut self.use_count)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExperimentData {
    pub name: String,
    pub enabled: bool,
}
impl Wire for ExperimentData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FurnaceOptions {
    pub left_furnace_tab: i32,
    pub filtering: bool,
    pub layout: i32,
}
impl Wire for FurnaceOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.left_furnace_tab)?;
        io.bool(&mut self.filtering)?;
        io.var_i32(&mut self.layout)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameRule {
    pub name: String,
    pub can_be_modified_by_player: bool,
    pub value: Value,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParameterKeyframeValue {
    pub time: f32,
    pub value: Vec3,
}
impl Wire for ParameterKeyframeValue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.time)?;
        io.vec3(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventoryAction {
    pub source_type: u32,
    pub window_id: Option<i8>,
    pub source_flags: Option<u32>,
    pub inventory_slot: u32,
    pub old_item: ItemInstance,
    pub new_item: ItemInstance,
}
impl Wire for InventoryAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.source_type)?;
        io.optional(&mut self.window_id, |v, io| io.i8(v))?;
        io.optional(&mut self.source_flags, |v, io| io.var_u32(v))?;
        io.var_u32(&mut self.inventory_slot)?;
        self.old_item.marshal(io)?;
        self.new_item.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NormalTransactionData {}
impl Wire for NormalTransactionData {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MismatchTransactionData {}
impl Wire for MismatchTransactionData {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UseItemTransactionData {
    pub legacy_request_id: i32,
    pub legacy_set_item_slots: Option<Vec<LegacySetItemSlot>>,
    pub actions: Vec<InventoryAction>,
    pub action_type: u32,
    pub trigger_type: u32,
    pub block_position: BlockPos,
    pub block_face: i32,
    pub hot_bar_slot: i32,
    pub hand: u8,
    pub held_item: ItemInstance,
    pub position: Vec3,
    pub clicked_position: Vec3,
    pub block_runtime_id: u32,
    pub client_prediction: u8,
    pub client_cooldown_state: u8,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UseItemOnEntityTransactionData {
    pub target_entity_runtime_id: u64,
    pub action_type: i32,
    pub hot_bar_slot: i32,
    pub hand: u8,
    pub held_item: ItemInstance,
    pub position: Vec3,
    pub clicked_position: Vec3,
}
impl Wire for UseItemOnEntityTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.target_entity_runtime_id)?;
        io.var_i32(&mut self.action_type)?;
        io.var_i32(&mut self.hot_bar_slot)?;
        io.u8(&mut self.hand)?;
        self.held_item.marshal(io)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.clicked_position)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReleaseItemTransactionData {
    pub action_type: i32,
    pub hot_bar_slot: i32,
    pub held_item: ItemInstance,
    pub head_position: Vec3,
    pub hand: u8,
}
impl Wire for ReleaseItemTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action_type)?;
        io.var_i32(&mut self.hot_bar_slot)?;
        self.held_item.marshal(io)?;
        io.vec3(&mut self.head_position)?;
        io.u8(&mut self.hand)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegacySetItemSlot {
    pub container_id: u8,
    pub slots: Vec<u8>,
}
impl Wire for LegacySetItemSlot {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.container_id)?;
        io.byte_slice(&mut self.slots)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemInstance {
    pub stack_network_id: i32,
    pub stack: ItemStack,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStack {
    pub item_type: ItemType,
    pub block_runtime_id: i32,
    pub count: u16,
    pub nbt_data: Compound,
    pub can_be_placed_on: Vec<String>,
    pub can_break: Vec<String>,
    pub blocking_tick: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackRequestItem {
    pub identifier: String,
    pub metadata_value: u32,
    pub block_runtime_id: i32,
    pub count: u16,
    pub nbt_data: Compound,
    pub can_be_placed_on: Vec<String>,
    pub can_break: Vec<String>,
    pub blocking_tick: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemType {
    pub network_id: i32,
    pub metadata_value: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemEntry {
    pub name: String,
    pub runtime_id: i16,
    pub component_based: bool,
    pub version: i32,
    pub data: Compound,
}
impl Wire for ItemEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.i16(&mut self.runtime_id)?;
        io.bool(&mut self.component_based)?;
        io.var_i32(&mut self.version)?;
        io.nbt(&mut self.data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialReducerOutput {
    pub network_id: i32,
    pub count: i32,
}
impl Wire for MaterialReducerOutput {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.network_id)?;
        io.var_i32(&mut self.count)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialReducer {
    pub input_item: ItemType,
    pub outputs: Vec<MaterialReducerOutput>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemDescriptorCount {
    pub descriptor: ItemDescriptor,
    pub count: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InvalidItemDescriptor {}
impl Wire for InvalidItemDescriptor {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DefaultItemDescriptor {
    pub name: String,
    pub metadata_value: i32,
}
impl Wire for DefaultItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.var_i32(&mut self.metadata_value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoLangItemDescriptor {
    pub expression: String,
    pub version: i16,
}
impl Wire for MoLangItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.expression)?;
        io.i16(&mut self.version)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemTagItemDescriptor {
    pub tag: String,
}
impl Wire for ItemTagItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.tag)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackRequestData {
    pub request_id: i32,
    pub actions: Vec<StackRequestAction>,
    pub filter_strings: Vec<String>,
    pub filter_cause: i32,
}
impl Wire for ItemStackRequestData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.request_id)?;
        io.slice(&mut self.actions, |v, io| v.marshal(io))?;
        io.slice(&mut self.filter_strings, |v, io| io.string(v))?;
        io.i32(&mut self.filter_cause)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackResponseData {
    pub status: u8,
    pub request_id: i32,
    pub container_info: Vec<StackResponseContainerInfo>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackResponseContainerInfo {
    pub container: FullContainerName,
    pub slot_info: Vec<StackResponseSlotInfo>,
}
impl Wire for StackResponseContainerInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.container.marshal(io)?;
        io.slice(&mut self.slot_info, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackResponseSlotInfo {
    pub slot: u8,
    pub hotbar_slot: u8,
    pub count: u8,
    pub stack_network_id: i32,
    pub custom_name: String,
    pub filtered_custom_name: Option<String>,
    pub durability_correction: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransferStackRequestAction {
    pub count: u8,
    pub source: StackRequestSlotInfo,
    pub destination: StackRequestSlotInfo,
}
impl Wire for TransferStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.count)?;
        self.source.marshal(io)?;
        self.destination.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeStackRequestAction {
    pub transfer_stack_request_action: TransferStackRequestAction,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaceStackRequestAction {
    pub transfer_stack_request_action: TransferStackRequestAction,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwapStackRequestAction {
    pub source: StackRequestSlotInfo,
    pub destination: StackRequestSlotInfo,
}
impl Wire for SwapStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.source.marshal(io)?;
        self.destination.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropStackRequestAction {
    pub count: u8,
    pub source: StackRequestSlotInfo,
    pub randomly: bool,
}
impl Wire for DropStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.count)?;
        self.source.marshal(io)?;
        io.bool(&mut self.randomly)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DestroyStackRequestAction {
    pub count: u8,
    pub source: StackRequestSlotInfo,
}
impl Wire for DestroyStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.count)?;
        self.source.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsumeStackRequestAction {
    pub destroy_stack_request_action: DestroyStackRequestAction,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateStackRequestAction {
    pub results_slot: u8,
}
impl Wire for CreateStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.results_slot)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabTableCombineStackRequestAction {}
impl Wire for LabTableCombineStackRequestAction {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BeaconPaymentStackRequestAction {
    pub primary_effect: i32,
    pub secondary_effect: i32,
}
impl Wire for BeaconPaymentStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.primary_effect)?;
        io.var_i32(&mut self.secondary_effect)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MineBlockStackRequestAction {
    pub hotbar_slot: i32,
    pub predicted_durability: i32,
    pub stack_network_id: i32,
}
impl Wire for MineBlockStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.hotbar_slot)?;
        io.var_i32(&mut self.predicted_durability)?;
        io.i32(&mut self.stack_network_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftRecipeStackRequestAction {
    pub recipe_network_id: u32,
    pub number_of_crafts: u8,
}
impl Wire for CraftRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.recipe_network_id)?;
        io.u8(&mut self.number_of_crafts)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutoCraftRecipeStackRequestAction {
    pub recipe_network_id: u32,
    pub number_of_crafts: u8,
    pub ingredients: Vec<ItemDescriptorCount>,
}
impl Wire for AutoCraftRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.recipe_network_id)?;
        io.u8(&mut self.number_of_crafts)?;
        io.slice(&mut self.ingredients, |v, io| {
            io.stack_request_item_descriptor_count(v)
        })?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftCreativeStackRequestAction {
    pub creative_item_network_id: u32,
    pub number_of_crafts: u8,
}
impl Wire for CraftCreativeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.creative_item_network_id)?;
        io.u8(&mut self.number_of_crafts)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftRecipeOptionalStackRequestAction {
    pub recipe_network_id: u32,
    pub filter_string_index: i32,
}
impl Wire for CraftRecipeOptionalStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.recipe_network_id)?;
        io.i32(&mut self.filter_string_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftGrindstoneRecipeStackRequestAction {
    pub recipe_network_id: u32,
    pub number_of_crafts: u8,
    pub cost: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftLoomRecipeStackRequestAction {
    pub pattern: String,
    pub times_crafted: u8,
}
impl Wire for CraftLoomRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.pattern)?;
        io.u8(&mut self.times_crafted)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftDiscPressStackRequestAction {
    pub track_sound_event_id: String,
    pub number_of_crafts: u8,
}
impl Wire for CraftDiscPressStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.track_sound_event_id)?;
        io.u8(&mut self.number_of_crafts)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftNonImplementedStackRequestAction {}
impl Wire for CraftNonImplementedStackRequestAction {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftResultsDeprecatedStackRequestAction {
    pub result_items: Vec<StackRequestItem>,
    pub times_crafted: u8,
}
impl Wire for CraftResultsDeprecatedStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.result_items, |v, io| v.marshal(io))?;
        io.u8(&mut self.times_crafted)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackRequestSlotInfo {
    pub container: FullContainerName,
    pub slot: u8,
    pub stack_network_id: i32,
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatchmakingStateOptions {
    pub triggering_player_name: Option<String>,
    pub triggered_by_local_player: Option<bool>,
}
impl Wire for MatchmakingStateOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.triggering_player_name, |v, io| io.string(v))?;
        io.optional(&mut self.triggered_by_local_player, |v, io| io.bool(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemoryCategoryCounter {
    pub category: u8,
    pub bytes: u64,
}
impl Wire for MemoryCategoryCounter {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.category)?;
        io.u64(&mut self.bytes)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityDiagnosticTimingInfo {
    pub display_name: String,
    pub entity: String,
    pub duration_nanos: u64,
    pub percent_of_total: u8,
    pub position: Option<Vec3>,
    pub dimension: Option<String>,
}
impl Wire for EntityDiagnosticTimingInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.display_name)?;
        io.string(&mut self.entity)?;
        io.u64(&mut self.duration_nanos)?;
        io.u8(&mut self.percent_of_total)?;
        io.optional(&mut self.position, |v, io| io.vec3(v))?;
        io.optional(&mut self.dimension, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SystemDiagnosticTimingInfo {
    pub display_name: String,
    pub system_index: u64,
    pub duration_nanos: u64,
    pub percent_of_total: u8,
}
impl Wire for SystemDiagnosticTimingInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.display_name)?;
        io.u64(&mut self.system_index)?;
        io.u64(&mut self.duration_nanos)?;
        io.u8(&mut self.percent_of_total)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SystemCategory {
    pub category_name: String,
    pub system_index: u64,
}
impl Wire for SystemCategory {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.category_name)?;
        io.u64(&mut self.system_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WhiskerScopeDataSummary {
    pub label: String,
    pub indentation: String,
    pub total_high_cost_ns: u64,
    pub total_mid_cost_ns: u64,
    pub total_low_cost_ns: u64,
}
impl Wire for WhiskerScopeDataSummary {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.label)?;
        io.string(&mut self.indentation)?;
        io.u64(&mut self.total_high_cost_ns)?;
        io.u64(&mut self.total_mid_cost_ns)?;
        io.u64(&mut self.total_low_cost_ns)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActorEvent {
    pub entity_runtime_id: u64,
    pub event_type: u8,
    pub event_data: i32,
    pub fire_at_position: Option<Vec3>,
}
impl Wire for ActorEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.event_type)?;
        io.var_i32(&mut self.event_data)?;
        io.optional(&mut self.fire_at_position, |v, io| io.vec3(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActorPickRequest {
    pub entity_unique_id: i64,
    pub hot_bar_slot: u8,
    pub with_data: bool,
}
impl Wire for ActorPickRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.u8(&mut self.hot_bar_slot)?;
        io.bool(&mut self.with_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddActor {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub entity_type: String,
    pub position: Vec3,
    pub velocity: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub head_yaw: f32,
    pub body_yaw: f32,
    pub attributes: Vec<AttributeValue>,
    pub entity_metadata: EntityMetadata,
    pub entity_properties: EntityProperties,
    pub entity_links: Vec<EntityLink>,
    pub passenger_of_block: Option<PassengerOfBlockData>,
}
impl Wire for AddActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.string(&mut self.entity_type)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.velocity)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.f32(&mut self.head_yaw)?;
        io.f32(&mut self.body_yaw)?;
        io.slice(&mut self.attributes, Wire::marshal)?;
        self.entity_metadata.marshal(io)?;
        self.entity_properties.marshal(io)?;
        io.slice(&mut self.entity_links, Wire::marshal)?;
        io.optional(&mut self.passenger_of_block, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddBehaviourTree {
    pub behaviour_tree: String,
}
impl Wire for AddBehaviourTree {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.behaviour_tree)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddItemActor {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub item: ItemInstance,
    pub position: Vec3,
    pub velocity: Vec3,
    pub entity_metadata: EntityMetadata,
    pub from_fishing: bool,
}
impl Wire for AddItemActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        self.item.marshal(io)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.velocity)?;
        self.entity_metadata.marshal(io)?;
        io.bool(&mut self.from_fishing)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddPainting {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub position: Vec3,
    pub direction: i32,
    pub title: String,
}
impl Wire for AddPainting {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.direction)?;
        io.string(&mut self.title)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddPlayer {
    pub uuid: Uuid,
    pub username: String,
    pub entity_runtime_id: u64,
    pub platform_chat_id: String,
    pub position: Vec3,
    pub velocity: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub head_yaw: f32,
    pub held_item: ItemInstance,
    pub game_type: i32,
    pub entity_metadata: EntityMetadata,
    pub entity_properties: EntityProperties,
    pub ability_data: AbilityData,
    pub entity_links: Vec<EntityLink>,
    pub passenger_of_block: Option<PassengerOfBlockData>,
    pub device_id: String,
    pub build_platform: i32,
}
impl Wire for AddPlayer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.username)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.string(&mut self.platform_chat_id)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.velocity)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.f32(&mut self.head_yaw)?;
        self.held_item.marshal(io)?;
        io.var_i32(&mut self.game_type)?;
        self.entity_metadata.marshal(io)?;
        self.entity_properties.marshal(io)?;
        self.ability_data.marshal(io)?;
        io.slice(&mut self.entity_links, Wire::marshal)?;
        io.optional(&mut self.passenger_of_block, Wire::marshal)?;
        io.string(&mut self.device_id)?;
        io.i32(&mut self.build_platform)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdventureSettings {
    pub flags: u32,
    pub command_permission_level: u32,
    pub action_permissions: u32,
    pub permission_level: u32,
    pub custom_stored_permissions: u32,
    pub player_unique_id: i64,
}
impl Wire for AdventureSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.flags)?;
        io.var_u32(&mut self.command_permission_level)?;
        io.var_u32(&mut self.action_permissions)?;
        io.var_u32(&mut self.permission_level)?;
        io.var_u32(&mut self.custom_stored_permissions)?;
        io.i64(&mut self.player_unique_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentAction {
    pub identifier: String,
    pub action: i32,
    pub response: Vec<u8>,
}
impl Wire for AgentAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.identifier)?;
        io.i32(&mut self.action)?;
        io.byte_slice(&mut self.response)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentAnimation {
    pub animation: u8,
    pub entity_runtime_id: u64,
}
impl Wire for AgentAnimation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.animation)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animate {
    pub action_type: u8,
    pub entity_runtime_id: u64,
    pub data: f32,
    pub swing_source: u8,
    pub hand: u8,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimateEntity {
    pub animation: String,
    pub next_state: String,
    pub stop_condition: String,
    pub stop_condition_version: i32,
    pub controller: String,
    pub blend_out_time: f32,
    pub entity_runtime_i_ds: Vec<u64>,
}
impl Wire for AnimateEntity {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.animation)?;
        io.string(&mut self.next_state)?;
        io.string(&mut self.stop_condition)?;
        io.i32(&mut self.stop_condition_version)?;
        io.string(&mut self.controller)?;
        io.f32(&mut self.blend_out_time)?;
        io.slice(&mut self.entity_runtime_i_ds, |v, io| io.var_u64(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnvilDamage {
    pub anvil_position: BlockPos,
}
impl Wire for AnvilDamage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.anvil_position)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutomationClientConnect {
    pub server_uri: String,
}
impl Wire for AutomationClientConnect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.server_uri)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvailableActorIdentifiers {
    pub serialised_entity_identifiers: Vec<u8>,
}
impl Wire for AvailableActorIdentifiers {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bytes(&mut self.serialised_entity_identifiers)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvailableCommands {
    pub enum_values: Vec<String>,
    pub chained_subcommand_values: Vec<String>,
    pub suffixes: Vec<String>,
    pub enums: Vec<CommandEnum>,
    pub chained_subcommands: Vec<ChainedSubcommand>,
    pub commands: Vec<Command>,
    pub dynamic_enums: Vec<DynamicEnum>,
    pub constraints: Vec<CommandEnumConstraint>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AwardAchievement {
    pub achievement_id: i32,
}
impl Wire for AwardAchievement {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.achievement_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiomeDefinitionList {
    pub biome_definitions: Vec<BiomeDefinition>,
    pub string_list: Vec<String>,
}
impl Wire for BiomeDefinitionList {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.biome_definitions, Wire::marshal)?;
        io.slice(&mut self.string_list, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockActorData {
    pub position: BlockPos,
    pub nbt_data: Compound,
}
impl Wire for BlockActorData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.nbt(&mut self.nbt_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockEvent {
    pub position: BlockPos,
    pub event_type: i32,
    pub event_data: i32,
}
impl Wire for BlockEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_i32(&mut self.event_type)?;
        io.var_i32(&mut self.event_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockPickRequest {
    pub position: BlockPos,
    pub add_block_nbt: bool,
    pub hot_bar_slot: u8,
}
impl Wire for BlockPickRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.bool(&mut self.add_block_nbt)?;
        io.u8(&mut self.hot_bar_slot)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BookEdit {
    pub inventory_slot: i32,
    pub action_type: u32,
    pub page_number: i32,
    pub secondary_page_number: i32,
    pub text: String,
    pub photo_name: String,
    pub title: String,
    pub author: String,
    pub xuid: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossEvent {
    pub boss_entity_unique_id: i64,
    pub event_type: u8,
    pub boss_bar_title: String,
    pub filtered_boss_bar_title: String,
    pub health_percentage: f32,
    pub colour: u8,
    pub overlay: u8,
}
impl Wire for BossEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.boss_entity_unique_id)?;
        io.u8(&mut self.event_type)?;
        io.string(&mut self.boss_bar_title)?;
        io.string(&mut self.filtered_boss_bar_title)?;
        io.f32(&mut self.health_percentage)?;
        io.u8(&mut self.colour)?;
        io.u8(&mut self.overlay)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Camera {
    pub camera_entity_unique_id: i64,
    pub target_player_unique_id: i64,
}
impl Wire for Camera {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.camera_entity_unique_id)?;
        io.var_i64(&mut self.target_player_unique_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssist {
    pub preset: String,
    pub angle: Vec2,
    pub distance: f32,
    pub target_mode: u8,
    pub action: u8,
    pub show_debug_render: bool,
}
impl Wire for CameraAimAssist {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.preset)?;
        io.vec2(&mut self.angle)?;
        io.f32(&mut self.distance)?;
        io.u8(&mut self.target_mode)?;
        io.u8(&mut self.action)?;
        io.bool(&mut self.show_debug_render)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistActorPriority {
    pub priority_data: Vec<CameraAimAssistActorPriorityData>,
}
impl Wire for CameraAimAssistActorPriority {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.priority_data, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraAimAssistPresets {
    pub categories: Vec<CameraAimAssistCategory>,
    pub presets: Vec<CameraAimAssistPreset>,
    pub operation: u8,
}
impl Wire for CameraAimAssistPresets {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.categories, Wire::marshal)?;
        io.slice(&mut self.presets, Wire::marshal)?;
        io.u8(&mut self.operation)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraInstruction {
    pub set: Option<CameraInstructionSet>,
    pub clear: Option<bool>,
    pub fade: Option<CameraInstructionFade>,
    pub target: Option<CameraInstructionTarget>,
    pub remove_target: Option<bool>,
    pub field_of_view: Option<CameraInstructionFieldOfView>,
    pub spline: Option<CameraSplineInstruction>,
    pub attach_to_entity: Option<i64>,
    pub detach_from_entity: Option<bool>,
}
impl Wire for CameraInstruction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.set, Wire::marshal)?;
        io.optional(&mut self.clear, |v, io| io.bool(v))?;
        io.optional(&mut self.fade, Wire::marshal)?;
        io.optional(&mut self.target, Wire::marshal)?;
        io.optional(&mut self.remove_target, |v, io| io.bool(v))?;
        io.optional(&mut self.field_of_view, Wire::marshal)?;
        io.optional(&mut self.spline, Wire::marshal)?;
        io.optional(&mut self.attach_to_entity, |v, io| io.i64(v))?;
        io.optional(&mut self.detach_from_entity, |v, io| io.bool(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraPresets {
    pub presets: Vec<CameraPreset>,
}
impl Wire for CameraPresets {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.presets, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraShake {
    pub intensity: f32,
    pub duration: f32,
    pub kind: u8,
    pub action: u8,
}
impl Wire for CameraShake {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.intensity)?;
        io.f32(&mut self.duration)?;
        io.u8(&mut self.kind)?;
        io.u8(&mut self.action)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSpline {
    pub splines: Vec<CameraSplineDefinition>,
}
impl Wire for CameraSpline {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.splines, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeDimension {
    pub dimension: i32,
    pub position: Vec3,
    pub respawn: bool,
    pub loading_screen_id: Option<u32>,
}
impl Wire for ChangeDimension {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.dimension)?;
        io.vec3(&mut self.position)?;
        io.bool(&mut self.respawn)?;
        io.optional(&mut self.loading_screen_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeMobProperty {
    pub entity_unique_id: i64,
    pub property: String,
    pub bool_value: bool,
    pub string_value: String,
    pub int_value: i32,
    pub float_value: f32,
}
impl Wire for ChangeMobProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.string(&mut self.property)?;
        io.bool(&mut self.bool_value)?;
        io.string(&mut self.string_value)?;
        io.var_i32(&mut self.int_value)?;
        io.f32(&mut self.float_value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chat {
    pub signed_chat: SignedChat,
    pub room_id: Option<String>,
    pub formatting: Option<ChatFormatting>,
}
impl Wire for Chat {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.signed_chat.marshal(io)?;
        io.optional(&mut self.room_id, |v, io| io.string(v))?;
        io.optional(&mut self.formatting, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkRadiusUpdated {
    pub chunk_radius: i32,
}
impl Wire for ChunkRadiusUpdated {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.chunk_radius)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundCloseForm {}
impl Wire for ClientBoundCloseForm {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundControlSchemeSet {
    pub control_scheme: u8,
}
impl Wire for ClientBoundControlSchemeSet {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.control_scheme)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDebugRenderer {
    pub kind: u32,
    pub data: Option<DebugMarkerData>,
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCacheBlobStatus {
    pub miss_hashes: Vec<u64>,
    pub hit_hashes: Vec<u64>,
}
impl Wire for ClientCacheBlobStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.miss_hashes, |v, io| io.u64(v))?;
        io.slice(&mut self.hit_hashes, |v, io| io.u64(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCacheMissResponse {
    pub blobs: Vec<CacheBlob>,
}
impl Wire for ClientCacheMissResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.blobs, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCacheStatus {
    pub enabled: bool,
}
impl Wire for ClientCacheStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCameraAimAssist {
    pub preset_id: String,
    pub action: u8,
    pub allow_aim_assist: bool,
}
impl Wire for ClientCameraAimAssist {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.preset_id)?;
        io.u8(&mut self.action)?;
        io.bool(&mut self.allow_aim_assist)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientCheatAbility {
    pub ability_data: AbilityData,
}
impl Wire for ClientCheatAbility {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.ability_data.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientMovementPredictionSync {
    pub actor_flags: Bitset,
    pub bounding_box_scale: f32,
    pub bounding_box_width: f32,
    pub bounding_box_height: f32,
    pub movement_speed: f32,
    pub underwater_movement_speed: f32,
    pub lava_movement_speed: f32,
    pub jump_strength: f32,
    pub health: f32,
    pub hunger: f32,
    pub friction_modifier: f32,
    pub bounciness: f32,
    pub air_drag_modifier: f32,
    pub entity_unique_id: i64,
    pub flying: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientStartItemCooldown {
    pub category: String,
    pub duration: i32,
}
impl Wire for ClientStartItemCooldown {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.category)?;
        io.var_i32(&mut self.duration)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientToServerHandshake {}
impl Wire for ClientToServerHandshake {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundAttributeLayerSync {
    pub payload_type: u32,
    pub layers: Vec<AttributeLayerData>,
    pub layer_name: String,
    pub dimension_id: i32,
    pub settings: AttributeLayerSettings,
    pub environment_attributes: Vec<EnvironmentAttributeData>,
    pub remove_attribute_names: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataDrivenUICloseScreen {
    pub form_id: Option<u32>,
}
impl Wire for ClientBoundDataDrivenUICloseScreen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.form_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataDrivenUIReload {}
impl Wire for ClientBoundDataDrivenUIReload {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataDrivenUIShowScreen {
    pub screen_id: String,
    pub form_id: u32,
    pub data_instance_id: Option<u32>,
}
impl Wire for ClientBoundDataDrivenUIShowScreen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.screen_id)?;
        io.u32(&mut self.form_id)?;
        io.optional(&mut self.data_instance_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataStore {
    pub updates: Vec<DataStoreChangeEntry>,
}
impl Wire for ClientBoundDataStore {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.updates, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundMatchmakingState {
    pub state: u8,
    pub destination_name: String,
    pub options: Option<MatchmakingStateOptions>,
}
impl Wire for ClientboundMatchmakingState {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.state)?;
        io.string(&mut self.destination_name)?;
        io.optional(&mut self.options, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundMusicPlaybackFailure {
    pub failures: Vec<MusicPlaybackFailureEntry>,
}
impl Wire for ClientboundMusicPlaybackFailure {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.failures, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundOnlineMusicPlaybackResponse {
    pub request_id: u32,
    pub state: u8,
    pub shared_metadata: String,
    pub playback_content: String,
}
impl Wire for ClientboundOnlineMusicPlaybackResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.request_id)?;
        io.music_playback_state(&mut self.state)?;
        io.string(&mut self.shared_metadata)?;
        io.string(&mut self.playback_content)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundPlayAudioContent {
    pub shared_metadata: String,
    pub playback_content: String,
    pub playback_type: u8,
    pub sound: PlaySound,
}
impl Wire for ClientboundPlayAudioContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.shared_metadata)?;
        io.string(&mut self.playback_content)?;
        io.audio_content_playback_type(&mut self.playback_type)?;
        self.sound.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundStonecutterSetRecipe {
    pub player_unique_id: i64,
    pub container_id: u8,
    pub recipe_index: i32,
}
impl Wire for ClientboundStonecutterSetRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.player_unique_id)?;
        io.u8(&mut self.container_id)?;
        io.var_i32(&mut self.recipe_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundTextureShift {
    pub action_id: u8,
    pub collection_name: String,
    pub from_step: String,
    pub to_step: String,
    pub all_steps: Vec<String>,
    pub current_length_ticks: u64,
    pub total_length_ticks: u64,
    pub enabled: bool,
}
impl Wire for ClientBoundTextureShift {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_id)?;
        io.string(&mut self.collection_name)?;
        io.string(&mut self.from_step)?;
        io.string(&mut self.to_step)?;
        io.slice(&mut self.all_steps, |v, io| io.string(v))?;
        io.var_u64(&mut self.current_length_ticks)?;
        io.var_u64(&mut self.total_length_ticks)?;
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientboundUpdateSoundData {
    pub server_sound_handle: u64,
    pub update: SoundDataUpdate,
}
impl Wire for ClientboundUpdateSoundData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u64(&mut self.server_sound_handle)?;
        self.update.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilder {
    pub url: String,
    pub should_open_code_builder: bool,
}
impl Wire for CodeBuilder {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.url)?;
        io.bool(&mut self.should_open_code_builder)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBuilderSource {
    pub operation: u8,
    pub category: u8,
    pub code_status: u8,
}
impl Wire for CodeBuilderSource {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.operation)?;
        io.u8(&mut self.category)?;
        io.u8(&mut self.code_status)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandBlockUpdate {
    pub block: bool,
    pub position: BlockPos,
    pub mode: u32,
    pub needs_redstone: bool,
    pub conditional: bool,
    pub minecart_entity_runtime_id: u64,
    pub command: String,
    pub last_output: String,
    pub name: String,
    pub filtered_name: String,
    pub should_track_output: bool,
    pub tick_delay: u32,
    pub execute_on_first_tick: bool,
    pub last_output_is_raw_message: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOutput {
    pub command_origin: CommandOrigin,
    pub output_type: u8,
    pub success_count: u32,
    pub output_messages: Vec<CommandOutputMessage>,
    pub data_set: Option<String>,
}
impl Wire for CommandOutput {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.command_origin.marshal(io)?;
        io.command_output_types(&mut self.output_type)?;
        io.u32(&mut self.success_count)?;
        io.slice(&mut self.output_messages, Wire::marshal)?;
        io.optional(&mut self.data_set, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandRequest {
    pub command_line: String,
    pub command_origin: CommandOrigin,
    pub internal: bool,
    pub version: String,
}
impl Wire for CommandRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.command_line)?;
        self.command_origin.marshal(io)?;
        io.bool(&mut self.internal)?;
        io.string(&mut self.version)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompletedUsingItem {
    pub used_item_id: i16,
    pub use_method: i32,
}
impl Wire for CompletedUsingItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.used_item_id)?;
        io.i32(&mut self.use_method)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerClose {
    pub window_id: u8,
    pub container_type: u8,
    pub server_side: bool,
}
impl Wire for ContainerClose {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.container_type)?;
        io.bool(&mut self.server_side)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerOpen {
    pub window_id: u8,
    pub container_type: u8,
    pub container_position: BlockPos,
    pub container_entity_unique_id: i64,
}
impl Wire for ContainerOpen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.container_type)?;
        io.block_pos(&mut self.container_position)?;
        io.var_i64(&mut self.container_entity_unique_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerRegistryCleanup {
    pub removed_containers: Vec<FullContainerName>,
}
impl Wire for ContainerRegistryCleanup {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.removed_containers, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerSetData {
    pub window_id: u8,
    pub key: i32,
    pub value: i32,
}
impl Wire for ContainerSetData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.var_i32(&mut self.key)?;
        io.var_i32(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CorrectPlayerMovePrediction {
    pub prediction_type: u8,
    pub position: Vec3,
    pub delta: Vec3,
    pub rotation: Vec2,
    pub vehicle_angular_velocity: Option<f32>,
    pub on_ground: bool,
    pub tick: u64,
}
impl Wire for CorrectPlayerMovePrediction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.prediction_type)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.delta)?;
        io.vec2(&mut self.rotation)?;
        io.optional(&mut self.vehicle_angular_velocity, |v, io| io.f32(v))?;
        io.bool(&mut self.on_ground)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftingData {
    pub shaped_recipes: Vec<ShapedRecipe>,
    pub shapeless_recipes: Vec<ShapelessRecipe>,
    pub multi_recipes: Vec<MultiRecipe>,
    pub user_data_shapeless_recipes: Vec<UserDataShapelessRecipe>,
    pub shapeless_chemistry_recipes: Vec<ShapelessChemistryRecipe>,
    pub shaped_chemistry_recipes: Vec<ShapedChemistryRecipe>,
    pub smithing_transform_recipes: Vec<SmithingTransformRecipe>,
    pub smithing_trim_recipes: Vec<SmithingTrimRecipe>,
    pub potion_recipes: Vec<PotionRecipe>,
    pub potion_container_change_recipes: Vec<PotionContainerChangeRecipe>,
    pub material_reducers: Vec<MaterialReducer>,
    pub clear_recipes: bool,
}
impl Wire for CraftingData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.shaped_recipes, Wire::marshal)?;
        io.slice(&mut self.shapeless_recipes, Wire::marshal)?;
        io.slice(&mut self.multi_recipes, Wire::marshal)?;
        io.slice(&mut self.user_data_shapeless_recipes, Wire::marshal)?;
        io.slice(&mut self.shapeless_chemistry_recipes, Wire::marshal)?;
        io.slice(&mut self.shaped_chemistry_recipes, Wire::marshal)?;
        io.slice(&mut self.smithing_transform_recipes, Wire::marshal)?;
        io.slice(&mut self.smithing_trim_recipes, Wire::marshal)?;
        io.slice(&mut self.potion_recipes, Wire::marshal)?;
        io.slice(&mut self.potion_container_change_recipes, Wire::marshal)?;
        io.slice(&mut self.material_reducers, |v, io| v.marshal(io))?;
        io.bool(&mut self.clear_recipes)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatePhoto {
    pub entity_unique_id: i64,
    pub photo_name: String,
    pub item_name: String,
}
impl Wire for CreatePhoto {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.string(&mut self.photo_name)?;
        io.string(&mut self.item_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreativeContent {
    pub groups: Vec<CreativeGroup>,
    pub items: Vec<CreativeItem>,
}
impl Wire for CreativeContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.groups, Wire::marshal)?;
        io.slice(&mut self.items, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurrentStructureFeature {
    pub current_feature: String,
}
impl Wire for CurrentStructureFeature {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.current_feature)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeathInfo {
    pub cause: String,
    pub messages: Vec<String>,
}
impl Wire for DeathInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.cause)?;
        io.slice(&mut self.messages, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugInfo {
    pub player_unique_id: i64,
    pub data: Vec<u8>,
}
impl Wire for DebugInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.player_unique_id)?;
        io.byte_slice(&mut self.data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DimensionData {
    pub definitions: Vec<DimensionDefinition>,
}
impl Wire for DimensionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.definitions, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disconnect {
    pub reason: i32,
    pub hide_disconnection_screen: bool,
    pub message: String,
    pub filtered_message: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditorNetwork {
    pub route_to_manager: bool,
    pub raw_variant_name: String,
    pub raw_variant_data: String,
}
impl Wire for EditorNetwork {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.route_to_manager)?;
        io.string(&mut self.raw_variant_name)?;
        io.string(&mut self.raw_variant_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationResourceURI {
    pub resource: EducationSharedResourceURI,
}
impl Wire for EducationResourceURI {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.resource.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationSettings {
    pub code_builder_default_uri: String,
    pub code_builder_title: String,
    pub can_resize_code_builder: bool,
    pub disable_legacy_title_bar: bool,
    pub post_process_filter: String,
    pub screenshot_border_path: String,
    pub agent_capabilities: Option<EducationAgentCapabilities>,
    pub override_uri: Option<String>,
    pub has_quiz: bool,
    pub external_link_settings: Option<EducationExternalLinkSettings>,
}
impl Wire for EducationSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.code_builder_default_uri)?;
        io.string(&mut self.code_builder_title)?;
        io.bool(&mut self.can_resize_code_builder)?;
        io.bool(&mut self.disable_legacy_title_bar)?;
        io.string(&mut self.post_process_filter)?;
        io.string(&mut self.screenshot_border_path)?;
        io.optional(&mut self.agent_capabilities, Wire::marshal)?;
        io.optional(&mut self.override_uri, |v, io| io.string(v))?;
        io.bool(&mut self.has_quiz)?;
        io.optional(&mut self.external_link_settings, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Emote {
    pub entity_runtime_id: u64,
    pub emote_length: u32,
    pub emote_id: String,
    pub xuid: String,
    pub platform_id: String,
    pub flags: u8,
}
impl Wire for Emote {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.string(&mut self.emote_id)?;
        io.var_u32(&mut self.emote_length)?;
        io.string(&mut self.xuid)?;
        io.string(&mut self.platform_id)?;
        io.u8(&mut self.flags)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmoteList {
    pub player_runtime_id: u64,
    pub emote_pieces: Vec<Uuid>,
}
impl Wire for EmoteList {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.player_runtime_id)?;
        io.slice(&mut self.emote_pieces, |v, io| io.uuid(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    pub entity_runtime_id: i64,
    pub use_player_id: bool,
    pub event: EventData,
}
impl Wire for Event {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_runtime_id)?;
        io.event_type(&mut self.event)?;
        io.bool(&mut self.use_player_id)?;
        io.event_ordinal(&mut self.event)?;
        self.event.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeatureRegistry {
    pub features: Vec<GenerationFeature>,
}
impl Wire for FeatureRegistry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.features, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterText {
    pub text: String,
    pub from_server: bool,
}
impl Wire for FilterText {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.text)?;
        io.bool(&mut self.from_server)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameRulesChanged {
    pub game_rules: Vec<GameRule>,
}
impl Wire for GameRulesChanged {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.game_rules, |v, io| v.marshal(io))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameTestRequest {
    pub name: String,
    pub rotation: u8,
    pub repetitions: i32,
    pub position: BlockPos,
    pub stop_on_error: bool,
    pub tests_per_row: i32,
    pub max_tests_per_batch: i32,
}
impl Wire for GameTestRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.max_tests_per_batch)?;
        io.var_i32(&mut self.repetitions)?;
        io.u8(&mut self.rotation)?;
        io.bool(&mut self.stop_on_error)?;
        io.block_pos(&mut self.position)?;
        io.var_i32(&mut self.tests_per_row)?;
        io.string(&mut self.name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameTestResults {
    pub name: String,
    pub succeeded: bool,
    pub error: String,
}
impl Wire for GameTestResults {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.succeeded)?;
        io.string(&mut self.error)?;
        io.string(&mut self.name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphicsOverrideParameter {
    pub values: Vec<ParameterKeyframeValue>,
    pub float_value: Option<f32>,
    pub vec3_value: Option<Vec3>,
    pub biome_identifier: String,
    pub player_identifier: Option<String>,
    pub parameter_type: u8,
    pub reset: bool,
}
impl Wire for GraphicsOverrideParameter {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.values, Wire::marshal)?;
        io.optional(&mut self.float_value, |v, io| io.f32(v))?;
        io.optional(&mut self.vec3_value, |v, io| io.vec3(v))?;
        io.string(&mut self.biome_identifier)?;
        io.optional(&mut self.player_identifier, |v, io| io.string(v))?;
        io.u8(&mut self.parameter_type)?;
        io.bool(&mut self.reset)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GUIDataPickItem {
    pub item_name: String,
    pub item_effects: String,
    pub hot_bar_slot: i32,
}
impl Wire for GUIDataPickItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.item_name)?;
        io.string(&mut self.item_effects)?;
        io.i32(&mut self.hot_bar_slot)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HurtArmour {
    pub cause: i32,
    pub damage: i32,
    pub armour_slots: u64,
}
impl Wire for HurtArmour {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.cause)?;
        io.var_i32(&mut self.damage)?;
        io.var_u64(&mut self.armour_slots)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interact {
    pub action_type: u8,
    pub target_entity_runtime_id: u64,
    pub position: Option<Vec3>,
}
impl Wire for Interact {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        io.var_u64(&mut self.target_entity_runtime_id)?;
        io.optional(&mut self.position, |v, io| io.vec3(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventoryContent {
    pub window_id: u32,
    pub content: Vec<ItemInstance>,
    pub container: FullContainerName,
    pub storage_item: ItemInstance,
}
impl Wire for InventoryContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.window_id)?;
        io.slice(&mut self.content, |v, io| v.marshal(io))?;
        self.container.marshal(io)?;
        self.storage_item.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventorySlot {
    pub window_id: u32,
    pub slot: u32,
    pub container: Option<FullContainerName>,
    pub storage_item: Option<ItemInstance>,
    pub new_item: ItemInstance,
}
impl Wire for InventorySlot {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.window_id)?;
        io.var_u32(&mut self.slot)?;
        io.optional(&mut self.container, Wire::marshal)?;
        io.optional(&mut self.storage_item, |v, io| v.marshal(io))?;
        self.new_item.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InventoryTransaction {
    pub legacy_request_id: i32,
    pub legacy_set_item_slots: Vec<LegacySetItemSlot>,
    pub actions: Vec<InventoryAction>,
    pub transaction_data: InventoryTransactionData,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemRegistry {
    pub items: Vec<ItemEntry>,
}
impl Wire for ItemRegistry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.items, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackRequest {
    pub requests: Vec<ItemStackRequestData>,
}
impl Wire for ItemStackRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.requests, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStackResponse {
    pub responses: Vec<ItemStackResponseData>,
}
impl Wire for ItemStackResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.responses, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JigsawStructureData {
    pub structure_data: Compound,
}
impl Wire for JigsawStructureData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.nbt(&mut self.structure_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabTable {
    pub action_type: u8,
    pub position: BlockPos,
    pub reaction_type: u8,
}
impl Wire for LabTable {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        io.block_pos(&mut self.position)?;
        io.u8(&mut self.reaction_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LecternUpdate {
    pub page: u8,
    pub page_count: u8,
    pub position: BlockPos,
}
impl Wire for LecternUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.page)?;
        io.u8(&mut self.page_count)?;
        io.block_pos(&mut self.position)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonProgress {
    pub identifier: String,
    pub action: i32,
    pub score: i32,
}
impl Wire for LessonProgress {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action)?;
        io.var_i32(&mut self.score)?;
        io.string(&mut self.identifier)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelChunk {
    pub position: ChunkPos,
    pub dimension: i32,
    pub sub_chunk_count: u32,
    pub sub_chunk_limit: Option<i32>,
    pub cache_enabled: bool,
    pub blob_hashes: Vec<u64>,
    pub raw_payload: Vec<u8>,
    pub client_biome_update: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelEvent {
    pub event_type: i32,
    pub position: Vec3,
    pub event_data: i32,
}
impl Wire for LevelEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.event_type)?;
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.event_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelEventGeneric {
    pub event_id: i32,
    pub serialised_event_data: Vec<u8>,
}
impl Wire for LevelEventGeneric {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.event_id)?;
        io.bytes(&mut self.serialised_event_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelSoundEvent {
    pub sound_type: String,
    pub position: Vec3,
    pub extra_data: i32,
    pub entity_type: String,
    pub baby_mob: bool,
    pub disable_relative_volume: bool,
    pub entity_unique_id: i64,
    pub fire_at_position: Option<Vec3>,
}
impl Wire for LevelSoundEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.sound_type)?;
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.extra_data)?;
        io.string(&mut self.entity_type)?;
        io.bool(&mut self.baby_mob)?;
        io.bool(&mut self.disable_relative_volume)?;
        io.i64(&mut self.entity_unique_id)?;
        io.optional(&mut self.fire_at_position, |v, io| io.vec3(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocatorBar {
    pub waypoints: Vec<LocatorBarWaypoint>,
}
impl Wire for LocatorBar {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.waypoints, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Login {
    pub client_protocol: i32,
    pub connection_request: Vec<u8>,
}
impl Wire for Login {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.be_i32(&mut self.client_protocol)?;
        io.byte_slice(&mut self.connection_request)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapCreateLockedCopy {
    pub original_map_id: i64,
    pub new_map_id: i64,
}
impl Wire for MapCreateLockedCopy {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.original_map_id)?;
        io.var_i64(&mut self.new_map_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapInfoRequest {
    pub map_id: i64,
    pub client_pixels: Vec<PixelRequest>,
}
impl Wire for MapInfoRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.map_id)?;
        io.slice_u32(&mut self.client_pixels, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobArmourEquipment {
    pub entity_runtime_id: u64,
    pub helmet: ItemInstance,
    pub chestplate: ItemInstance,
    pub leggings: ItemInstance,
    pub boots: ItemInstance,
    pub body: ItemInstance,
}
impl Wire for MobArmourEquipment {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        self.helmet.marshal(io)?;
        self.chestplate.marshal(io)?;
        self.leggings.marshal(io)?;
        self.boots.marshal(io)?;
        self.body.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobEffect {
    pub entity_runtime_id: u64,
    pub operation: u8,
    pub effect_type: i32,
    pub amplifier: i32,
    pub particles: bool,
    pub duration: i32,
    pub tick: u64,
    pub ambient: bool,
}
impl Wire for MobEffect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.operation)?;
        io.var_i32(&mut self.effect_type)?;
        io.var_i32(&mut self.amplifier)?;
        io.bool(&mut self.particles)?;
        io.var_i32(&mut self.duration)?;
        io.var_u64(&mut self.tick)?;
        io.bool(&mut self.ambient)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobEquipment {
    pub entity_runtime_id: u64,
    pub new_item: ItemInstance,
    pub inventory_slot: u8,
    pub hot_bar_slot: u8,
    pub window_id: u8,
}
impl Wire for MobEquipment {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        self.new_item.marshal(io)?;
        io.u8(&mut self.inventory_slot)?;
        io.u8(&mut self.hot_bar_slot)?;
        io.u8(&mut self.window_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModalFormRequest {
    pub form_id: u32,
    pub form_data: Vec<u8>,
}
impl Wire for ModalFormRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.form_id)?;
        io.byte_slice(&mut self.form_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModalFormResponse {
    pub form_id: u32,
    pub response_data: Option<Vec<u8>>,
    pub cancel_reason: Option<u8>,
}
impl Wire for ModalFormResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.form_id)?;
        io.optional(&mut self.response_data, |v, io| io.byte_slice(v))?;
        io.optional(&mut self.cancel_reason, |v, io| io.u8(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionPredictionHints {
    pub entity_runtime_id: u64,
    pub velocity: Vec3,
    pub on_ground: bool,
}
impl Wire for MotionPredictionHints {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.velocity)?;
        io.bool(&mut self.on_ground)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoveActorAbsolute {
    pub entity_runtime_id: u64,
    pub flags: u8,
    pub position: Vec3,
    pub rotation: Vec3,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoveActorDelta {
    pub entity_runtime_id: u64,
    pub position_x: Option<f32>,
    pub position_y: Option<f32>,
    pub position_z: Option<f32>,
    pub rotation_x: Option<f32>,
    pub rotation_y: Option<f32>,
    pub rotation_y_head: Option<f32>,
    pub on_ground: bool,
    pub force_move: bool,
    pub force_move_local_entity: bool,
    pub force_completion: bool,
    pub ticks: u64,
}
impl Wire for MoveActorDelta {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.optional(&mut self.position_x, |v, io| io.f32(v))?;
        io.optional(&mut self.position_y, |v, io| io.f32(v))?;
        io.optional(&mut self.position_z, |v, io| io.f32(v))?;
        io.optional(&mut self.rotation_x, |v, io| io.angle(v))?;
        io.optional(&mut self.rotation_y, |v, io| io.angle(v))?;
        io.optional(&mut self.rotation_y_head, |v, io| io.angle(v))?;
        io.bool(&mut self.on_ground)?;
        io.bool(&mut self.force_move)?;
        io.bool(&mut self.force_move_local_entity)?;
        io.bool(&mut self.force_completion)?;
        io.var_u64(&mut self.ticks)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovePlayer {
    pub entity_runtime_id: u64,
    pub position: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub head_yaw: f32,
    pub mode: u8,
    pub on_ground: bool,
    pub ridden_entity_runtime_id: u64,
    pub teleport_data: Option<TeleportData>,
    pub tick: u64,
}
impl Wire for MovePlayer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.position)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.f32(&mut self.head_yaw)?;
        io.u8(&mut self.mode)?;
        io.bool(&mut self.on_ground)?;
        io.var_u64(&mut self.ridden_entity_runtime_id)?;
        io.optional(&mut self.teleport_data, Wire::marshal)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementEffect {
    pub entity_runtime_id: u64,
    pub kind: i32,
    pub duration: i32,
    pub tick: u64,
}
impl Wire for MovementEffect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.var_i32(&mut self.kind)?;
        io.var_i32(&mut self.duration)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiPlayerSettings {
    pub action_type: i32,
}
impl Wire for MultiPlayerSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkChunkPublisherUpdate {
    pub position: BlockPos,
    pub radius: u32,
    pub saved_chunks: Vec<ChunkPos>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkSettings {
    pub compression_threshold: u16,
    pub compression_algorithm: u16,
    pub client_throttle: bool,
    pub client_throttle_threshold: u8,
    pub client_throttle_scalar: f32,
    pub sctp_recovery_profile: u8,
}
impl Wire for NetworkSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u16(&mut self.compression_threshold)?;
        io.u16(&mut self.compression_algorithm)?;
        io.bool(&mut self.client_throttle)?;
        io.u8(&mut self.client_throttle_threshold)?;
        io.f32(&mut self.client_throttle_scalar)?;
        io.u8(&mut self.sctp_recovery_profile)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkStackLatency {
    pub timestamp: i64,
    pub needs_response: bool,
}
impl Wire for NetworkStackLatency {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.timestamp)?;
        io.bool(&mut self.needs_response)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NPCDialogue {
    pub entity_unique_id: u64,
    pub action_type: i32,
    pub dialogue: String,
    pub scene_name: String,
    pub npc_name: String,
    pub action_json: String,
}
impl Wire for NPCDialogue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u64(&mut self.entity_unique_id)?;
        io.var_i32(&mut self.action_type)?;
        io.string(&mut self.dialogue)?;
        io.string(&mut self.scene_name)?;
        io.string(&mut self.npc_name)?;
        io.string(&mut self.action_json)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NPCRequest {
    pub entity_runtime_id: u64,
    pub request_type: u8,
    pub command_string: String,
    pub action_type: u8,
    pub scene_name: String,
}
impl Wire for NPCRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.request_type)?;
        io.string(&mut self.command_string)?;
        io.u8(&mut self.action_type)?;
        io.string(&mut self.scene_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnScreenTextureAnimation {
    pub animation_type: u32,
}
impl Wire for OnScreenTextureAnimation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.animation_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenSign {
    pub position: BlockPos,
    pub front_side: bool,
}
impl Wire for OpenSign {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.bool(&mut self.front_side)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PacketViolationWarning {
    pub kind: i32,
    pub severity: i32,
    pub packet_id: i32,
    pub violation_context: String,
}
impl Wire for PacketViolationWarning {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.kind)?;
        io.var_i32(&mut self.severity)?;
        io.var_i32(&mut self.packet_id)?;
        io.string(&mut self.violation_context)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyChanged {
    pub party_info: Option<PartyInfo>,
}
impl Wire for PartyChanged {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.party_info, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyInfo {
    pub party_id: String,
    pub party_leader: bool,
}
impl Wire for PartyInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.party_id)?;
        io.bool(&mut self.party_leader)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyDestinationCookieResponse {
    pub cookie: String,
    pub accepted: bool,
}
impl Wire for PartyDestinationCookieResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.cookie)?;
        io.bool(&mut self.accepted)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhotoInfoRequest {
    pub photo_id: i64,
}
impl Wire for PhotoInfoRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.photo_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhotoTransfer {
    pub photo_name: String,
    pub photo_data: Vec<u8>,
    pub book_id: String,
    pub photo_type: u8,
    pub source_type: u8,
    pub owner_entity_unique_id: i64,
    pub new_photo_name: String,
}
impl Wire for PhotoTransfer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.photo_name)?;
        io.byte_slice(&mut self.photo_data)?;
        io.string(&mut self.book_id)?;
        io.u8(&mut self.photo_type)?;
        io.u8(&mut self.source_type)?;
        io.i64(&mut self.owner_entity_unique_id)?;
        io.string(&mut self.new_photo_name)?;
        Ok(())
    }
}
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayStatus {
    pub status: i32,
}
impl Wire for PlayStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.be_i32(&mut self.status)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerAction {
    pub entity_runtime_id: u64,
    pub action_type: i32,
    pub block_position: BlockPos,
    pub result_position: BlockPos,
    pub block_face: i32,
}
impl Wire for PlayerAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.var_i32(&mut self.action_type)?;
        io.block_pos(&mut self.block_position)?;
        io.block_pos(&mut self.result_position)?;
        io.var_i32(&mut self.block_face)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerArmourDamage {
    pub list: Vec<PlayerArmourDamageEntry>,
}
impl Wire for PlayerArmourDamage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.list, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerAuthInput {
    pub pitch: f32,
    pub yaw: f32,
    pub position: Vec3,
    pub move_vector: Vec2,
    pub head_yaw: f32,
    pub input_data: InputFlags,
    pub input_mode: u32,
    pub play_mode: u32,
    pub interaction_model: i32,
    pub interact_pitch: f32,
    pub interact_yaw: f32,
    pub tick: u64,
    pub delta: Vec3,
    pub item_interaction_data: Option<UseItemTransactionData>,
    pub item_stack_request: Option<ItemStackRequestData>,
    pub block_actions: Option<Vec<PlayerBlockAction>>,
    pub vehicle_rotation: Option<Vec2>,
    pub client_predicted_vehicle: Option<i64>,
    pub analogue_move_vector: Vec2,
    pub camera_orientation: Vec3,
    pub raw_move_vector: Vec2,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerEnchantOptions {
    pub options: Vec<EnchantmentOption>,
}
impl Wire for PlayerEnchantOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.options, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerFog {
    pub stack: Vec<String>,
}
impl Wire for PlayerFog {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.stack, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerHotBar {
    pub selected_hot_bar_slot: u32,
    pub window_id: u8,
    pub select_hot_bar_slot: bool,
}
impl Wire for PlayerHotBar {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.selected_hot_bar_slot)?;
        io.u8(&mut self.window_id)?;
        io.bool(&mut self.select_hot_bar_slot)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerList {
    pub entries: Vec<PlayerListEntry>,
}
impl Wire for PlayerList {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.entries, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerLocation {
    pub kind: i32,
    pub entity_unique_id: i64,
    pub position: Vec3,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerSkin {
    pub uuid: Uuid,
    pub skin: Skin,
    pub new_skin_name: String,
    pub old_skin_name: String,
}
impl Wire for PlayerSkin {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        self.skin.marshal(io)?;
        io.string(&mut self.new_skin_name)?;
        io.string(&mut self.old_skin_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerToggleArmorVisibilityRequest {
    pub hide_armor: bool,
}
impl Wire for PlayerToggleArmorVisibilityRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.hide_armor)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerToggleCrafterSlotRequest {
    pub pos_x: i32,
    pub pos_y: i32,
    pub pos_z: i32,
    pub slot: u8,
    pub disabled: bool,
}
impl Wire for PlayerToggleCrafterSlotRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.pos_x)?;
        io.i32(&mut self.pos_y)?;
        io.i32(&mut self.pos_z)?;
        io.u8(&mut self.slot)?;
        io.bool(&mut self.disabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerUpdateEntityOverrides {
    pub entity_unique_id: i64,
    pub property_index: u32,
    pub kind: u32,
    pub int_value: i32,
    pub float_value: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerVideoCapture {
    pub action: u32,
    pub frame_rate: i32,
    pub file_prefix: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionTrackingDBClientRequest {
    pub request_action: u8,
    pub tracking_id: i32,
}
impl Wire for PositionTrackingDBClientRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.request_action)?;
        io.var_i32(&mut self.tracking_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionTrackingDBServerBroadcast {
    pub broadcast_action: u8,
    pub tracking_id: i32,
    pub payload: Compound,
}
impl Wire for PositionTrackingDBServerBroadcast {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.broadcast_action)?;
        io.var_i32(&mut self.tracking_id)?;
        io.nbt(&mut self.payload)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrimitiveShapes {
    pub shapes: Vec<PrimitiveShape>,
}
impl Wire for PrimitiveShapes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.shapes, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PurchaseReceipt {
    pub receipts: Vec<String>,
}
impl Wire for PurchaseReceipt {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.receipts, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordStarted {
    pub position: BlockPos,
    pub handle: u64,
}
impl Wire for RecordStarted {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.u64(&mut self.handle)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefreshEntitlements {}
impl Wire for RefreshEntitlements {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoveActor {
    pub entity_unique_id: i64,
}
impl Wire for RemoveActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoveObjective {
    pub objective_name: String,
}
impl Wire for RemoveObjective {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.objective_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestAbility {
    pub ability: i32,
    pub value: Value,
}
impl Wire for RequestAbility {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.ability)?;
        io.ability_value(&mut self.value)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestChunkRadius {
    pub chunk_radius: i32,
    pub max_chunk_radius: u8,
}
impl Wire for RequestChunkRadius {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.chunk_radius)?;
        io.u8(&mut self.max_chunk_radius)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestNetworkSettings {
    pub client_protocol: i32,
}
impl Wire for RequestNetworkSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.be_i32(&mut self.client_protocol)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestPermissions {
    pub entity_unique_id: i64,
    pub permission_level: i32,
    pub requested_permissions: u16,
}
impl Wire for RequestPermissions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i64(&mut self.entity_unique_id)?;
        io.var_i32(&mut self.permission_level)?;
        io.u16(&mut self.requested_permissions)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackChunkData {
    pub uuid: String,
    pub chunk_index: u32,
    pub data_offset: u64,
    pub data: Vec<u8>,
}
impl Wire for ResourcePackChunkData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.u32(&mut self.chunk_index)?;
        io.u64(&mut self.data_offset)?;
        io.byte_slice(&mut self.data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackChunkRequest {
    pub uuid: String,
    pub chunk_index: i32,
}
impl Wire for ResourcePackChunkRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.i32(&mut self.chunk_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackClientResponse {
    pub response: u32,
    pub packs_to_download: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackDataInfo {
    pub uuid: String,
    pub data_chunk_size: u32,
    pub chunk_count: u32,
    pub size: u64,
    pub hash: Vec<u8>,
    pub premium: bool,
    pub pack_type: u8,
}
impl Wire for ResourcePackDataInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.u32(&mut self.data_chunk_size)?;
        io.u32(&mut self.chunk_count)?;
        io.u64(&mut self.size)?;
        io.byte_slice(&mut self.hash)?;
        io.bool(&mut self.premium)?;
        io.u8(&mut self.pack_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackStack {
    pub texture_pack_required: bool,
    pub texture_packs: Vec<StackResourcePack>,
    pub base_game_version: String,
    pub experiments: Vec<ExperimentData>,
    pub experiments_previously_toggled: bool,
    pub editor_pack_types: u8,
}
impl Wire for ResourcePackStack {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.texture_pack_required)?;
        io.slice(&mut self.texture_packs, Wire::marshal)?;
        io.string(&mut self.base_game_version)?;
        io.slice_u32(&mut self.experiments, Wire::marshal)?;
        io.bool(&mut self.experiments_previously_toggled)?;
        io.u8(&mut self.editor_pack_types)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePacksInfo {
    pub texture_pack_required: bool,
    pub has_addons: bool,
    pub has_scripts: bool,
    pub force_disable_vibrant_visuals: bool,
    pub world_template_uuid: Uuid,
    pub world_template_version: String,
    pub texture_packs: Vec<TexturePackInfo>,
}
impl Wire for ResourcePacksInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.texture_pack_required)?;
        io.bool(&mut self.has_addons)?;
        io.bool(&mut self.has_scripts)?;
        io.bool(&mut self.force_disable_vibrant_visuals)?;
        io.uuid(&mut self.world_template_uuid)?;
        io.string(&mut self.world_template_version)?;
        io.slice(&mut self.texture_packs, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePacksReadyForValidation {}
impl Wire for ResourcePacksReadyForValidation {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Respawn {
    pub position: Vec3,
    pub state: u8,
    pub entity_runtime_id: u64,
}
impl Wire for Respawn {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        io.u8(&mut self.state)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptCustomEvent {
    pub event_name: String,
    pub event_data: Vec<u8>,
}
impl Wire for ScriptCustomEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.event_name)?;
        io.byte_slice(&mut self.event_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptMessage {
    pub identifier: String,
    pub data: Vec<u8>,
}
impl Wire for ScriptMessage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.identifier)?;
        io.byte_slice(&mut self.data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SendPartyDestinationCookie {
    pub cookie: String,
    pub intent: String,
    pub destination_name: String,
}
impl Wire for SendPartyDestinationCookie {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.cookie)?;
        io.string(&mut self.intent)?;
        io.string(&mut self.destination_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundDiagnostics {
    pub average_frames_per_second: f32,
    pub average_server_sim_tick_time: f32,
    pub average_client_sim_tick_time: f32,
    pub average_begin_frame_time: f32,
    pub average_input_time: f32,
    pub average_render_time: f32,
    pub average_end_frame_time: f32,
    pub average_remainder_time_percent: f32,
    pub average_unaccounted_time_percent: f32,
    pub memory_category_values: Vec<MemoryCategoryCounter>,
    pub entity_diagnostics: Vec<EntityDiagnosticTimingInfo>,
    pub system_diagnostics: Vec<SystemDiagnosticTimingInfo>,
    pub system_categories: Option<Vec<SystemCategory>>,
    pub whisker_scopes: Vec<WhiskerScopeDataSummary>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundLoadingScreen {
    pub kind: i32,
    pub loading_screen_id: Option<u32>,
}
impl Wire for ServerBoundLoadingScreen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.kind)?;
        io.optional(&mut self.loading_screen_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundPackSettingChange {
    pub pack_id: Uuid,
    pub pack_setting: PackSetting,
}
impl Wire for ServerBoundPackSettingChange {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.pack_id)?;
        self.pack_setting.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerPlayerPostMovePosition {
    pub position: Vec3,
}
impl Wire for ServerPlayerPostMovePosition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerPresenceInfo {
    pub presence_info: Option<PresenceInfo>,
}
impl Wire for ServerPresenceInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.presence_info, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerSettingsRequest {}
impl Wire for ServerSettingsRequest {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerSettingsResponse {
    pub form_id: u32,
    pub form_data: Vec<u8>,
}
impl Wire for ServerSettingsResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.form_id)?;
        io.byte_slice(&mut self.form_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerStats {
    pub server_time: f32,
    pub network_time: f32,
}
impl Wire for ServerStats {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.server_time)?;
        io.f32(&mut self.network_time)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerStoreInfo {
    pub store_info: Option<StoreEntryPointInfo>,
}
impl Wire for ServerStoreInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.store_info, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerToClientHandshake {
    pub jwt: Vec<u8>,
}
impl Wire for ServerToClientHandshake {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.byte_slice(&mut self.jwt)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundCursorItemDrag {
    pub state: u8,
}
impl Wire for ServerboundCursorItemDrag {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.state)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundDataDrivenScreenClosed {
    pub form_id: u32,
    pub close_reason: String,
}
impl Wire for ServerBoundDataDrivenScreenClosed {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.form_id)?;
        io.string(&mut self.close_reason)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundDataStore {
    pub update: DataStoreUpdate,
}
impl Wire for ServerBoundDataStore {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.update.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundMatchmakingCancel {}
impl Wire for ServerboundMatchmakingCancel {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundRegisterAudioContent {
    pub registrations: Vec<AudioContentRegistrationEntry>,
}
impl Wire for ServerboundRegisterAudioContent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.registrations, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundRequestOnlineMusicPlayback {
    pub request_id: u32,
    pub sound_event_name: String,
}
impl Wire for ServerboundRequestOnlineMusicPlayback {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.request_id)?;
        io.string(&mut self.sound_event_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundStonecutterSetRecipe {
    pub container_id: u8,
    pub recipe_index: i32,
}
impl Wire for ServerboundStonecutterSetRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.container_id)?;
        io.var_i32(&mut self.recipe_index)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetActorData {
    pub entity_runtime_id: u64,
    pub entity_metadata: EntityMetadata,
    pub entity_properties: EntityProperties,
    pub tick: u64,
}
impl Wire for SetActorData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        self.entity_metadata.marshal(io)?;
        self.entity_properties.marshal(io)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetActorLink {
    pub entity_link: EntityLink,
}
impl Wire for SetActorLink {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.entity_link.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetActorMotion {
    pub entity_runtime_id: u64,
    pub velocity: Vec3,
    pub tick: u64,
}
impl Wire for SetActorMotion {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.vec3(&mut self.velocity)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetCommandsEnabled {
    pub enabled: bool,
}
impl Wire for SetCommandsEnabled {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetDefaultGameType {
    pub game_type: i32,
}
impl Wire for SetDefaultGameType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.game_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetDifficulty {
    pub difficulty: u32,
}
impl Wire for SetDifficulty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.difficulty)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetDisplayObjective {
    pub display_slot: String,
    pub objective_name: String,
    pub display_name: String,
    pub criteria_name: String,
    pub sort_order: i32,
}
impl Wire for SetDisplayObjective {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.display_slot)?;
        io.string(&mut self.objective_name)?;
        io.string(&mut self.display_name)?;
        io.string(&mut self.criteria_name)?;
        io.var_i32(&mut self.sort_order)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetHealth {
    pub health: i32,
}
impl Wire for SetHealth {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.health)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetHud {
    pub elements: Vec<i32>,
    pub visibility: i32,
}
impl Wire for SetHud {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.elements, |v, io| io.var_i32(v))?;
        io.var_i32(&mut self.visibility)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetLastHurtBy {
    pub entity_type: i32,
}
impl Wire for SetLastHurtBy {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.entity_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetLocalPlayerAsInitialised {
    pub entity_runtime_id: u64,
}
impl Wire for SetLocalPlayerAsInitialised {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPassengerOfBlock {
    pub passenger_unique_id: i64,
    pub data: Option<PassengerOfBlockData>,
}
impl Wire for SetPassengerOfBlock {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.passenger_unique_id)?;
        io.optional(&mut self.data, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPlayerFurnaceOptions {
    pub furnace_type: u8,
    pub furnace_options: FurnaceOptions,
}
impl Wire for SetPlayerFurnaceOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.furnace_type)?;
        self.furnace_options.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPlayerGameType {
    pub game_type: i32,
}
impl Wire for SetPlayerGameType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.game_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetPlayerInventoryOptions {
    pub left_inventory_tab: i32,
    pub right_inventory_tab: i32,
    pub filtering: bool,
    pub inventory_layout: i32,
    pub crafting_layout: i32,
}
impl Wire for SetPlayerInventoryOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.left_inventory_tab)?;
        io.var_i32(&mut self.right_inventory_tab)?;
        io.bool(&mut self.filtering)?;
        io.var_i32(&mut self.inventory_layout)?;
        io.var_i32(&mut self.crafting_layout)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetScore {
    pub entries: Vec<ScoreboardEntry>,
}
impl Wire for SetScore {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.entries, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetScoreboardIdentity {
    pub action_type: u8,
    pub entries: Vec<ScoreboardIdentityEntry>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetSpawnPosition {
    pub spawn_type: i32,
    pub position: BlockPos,
    pub dimension: i32,
    pub spawn_position: BlockPos,
}
impl Wire for SetSpawnPosition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.spawn_type)?;
        io.block_pos(&mut self.position)?;
        io.var_i32(&mut self.dimension)?;
        io.block_pos(&mut self.spawn_position)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetTime {
    pub time: i32,
}
impl Wire for SetTime {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.time)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetTitle {
    pub action_type: i32,
    pub text: String,
    pub fade_in_duration: i32,
    pub remain_duration: i32,
    pub fade_out_duration: i32,
    pub xuid: String,
    pub platform_online_id: String,
    pub filtered_message: String,
}
impl Wire for SetTitle {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action_type)?;
        io.string(&mut self.text)?;
        io.var_i32(&mut self.fade_in_duration)?;
        io.var_i32(&mut self.remain_duration)?;
        io.var_i32(&mut self.fade_out_duration)?;
        io.string(&mut self.xuid)?;
        io.string(&mut self.platform_online_id)?;
        io.string(&mut self.filtered_message)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsCommand {
    pub command_line: String,
    pub suppress_output: bool,
}
impl Wire for SettingsCommand {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.command_line)?;
        io.bool(&mut self.suppress_output)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowCredits {
    pub player_runtime_id: u64,
    pub status_type: i32,
}
impl Wire for ShowCredits {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.player_runtime_id)?;
        io.var_i32(&mut self.status_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowProfile {
    pub xuid: String,
}
impl Wire for ShowProfile {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.xuid)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowStoreOffer {
    pub offer_id: Uuid,
    pub kind: u8,
}
impl Wire for ShowStoreOffer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.offer_id)?;
        io.u8(&mut self.kind)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimpleEvent {
    pub event_type: u16,
}
impl Wire for SimpleEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u16(&mut self.event_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimulationType {
    pub simulation_type: u8,
}
impl Wire for SimulationType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.simulation_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnExperienceOrb {
    pub position: Vec3,
    pub experience_amount: i32,
}
impl Wire for SpawnExperienceOrb {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.position)?;
        io.var_i32(&mut self.experience_amount)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnParticleEffect {
    pub dimension: u8,
    pub entity_unique_id: i64,
    pub position: Vec3,
    pub particle_name: String,
    pub mo_lang_variables: Option<Vec<u8>>,
}
impl Wire for SpawnParticleEffect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.dimension)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.vec3(&mut self.position)?;
        io.string(&mut self.particle_name)?;
        io.optional(&mut self.mo_lang_variables, |v, io| io.byte_slice(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartGame {
    pub entity_unique_id: i64,
    pub entity_runtime_id: u64,
    pub player_game_mode: i32,
    pub player_position: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub world_seed: i64,
    pub spawn_biome_type: i16,
    pub user_defined_biome_name: String,
    pub dimension: i32,
    pub generator: i32,
    pub world_game_mode: i32,
    pub hardcore: bool,
    pub difficulty: i32,
    pub world_spawn: BlockPos,
    pub achievements_disabled: bool,
    pub editor_world_type: i32,
    pub created_in_editor: bool,
    pub exported_from_editor: bool,
    pub editor_level_migration_version: i8,
    pub server_editor_connection_policy: i32,
    pub allow_anonymous_block_drops_in_editor_worlds: bool,
    pub day_cycle_lock_time: i32,
    pub education_edition_offer: u32,
    pub education_features_enabled: bool,
    pub education_product_id: String,
    pub rain_level: f32,
    pub lightning_level: f32,
    pub confirmed_platform_locked_content: bool,
    pub multi_player_game: bool,
    pub lan_broadcast_enabled: bool,
    pub xbl_broadcast_mode: i32,
    pub platform_broadcast_mode: i32,
    pub commands_enabled: bool,
    pub texture_pack_required: bool,
    pub game_rules: Vec<GameRule>,
    pub experiments: Vec<ExperimentData>,
    pub experiments_previously_toggled: bool,
    pub bonus_chest_enabled: bool,
    pub start_with_map_enabled: bool,
    pub player_permissions: u8,
    pub server_chunk_tick_radius: i32,
    pub has_locked_behaviour_pack: bool,
    pub has_locked_texture_pack: bool,
    pub from_locked_world_template: bool,
    pub msa_gamer_tags_only: bool,
    pub from_world_template: bool,
    pub world_template_settings_locked: bool,
    pub only_spawn_v1_villagers: bool,
    pub persona_disabled: bool,
    pub custom_skins_disabled: bool,
    pub emote_chat_muted: bool,
    pub base_game_version: String,
    pub limited_world_width: i32,
    pub limited_world_depth: i32,
    pub new_nether: bool,
    pub education_shared_resource_uri: EducationSharedResourceURI,
    pub force_experimental_gameplay: Option<bool>,
    pub level_id: String,
    pub world_name: String,
    pub template_content_identity: String,
    pub trial: bool,
    pub player_movement_settings: PlayerMovementSettings,
    pub time: i64,
    pub enchantment_seed: i32,
    pub blocks: Vec<BlockEntry>,
    pub multi_player_correlation_id: String,
    pub server_authoritative_inventory: bool,
    pub game_version: String,
    pub property_data: Compound,
    pub server_block_state_checksum: u64,
    pub client_side_generation: bool,
    pub world_template_id: Uuid,
    pub chat_restriction_level: u8,
    pub disable_player_interactions: bool,
    pub use_block_network_id_hashes: bool,
    pub server_authoritative_sound: bool,
    pub server_join_information: Option<ServerJoinInformation>,
    pub server_id: String,
    pub scenario_id: String,
    pub world_id: String,
    pub owner_id: String,
}
impl Wire for StartGame {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.var_i32(&mut self.player_game_mode)?;
        io.vec3(&mut self.player_position)?;
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.i64(&mut self.world_seed)?;
        io.i16(&mut self.spawn_biome_type)?;
        io.string(&mut self.user_defined_biome_name)?;
        io.var_i32(&mut self.dimension)?;
        io.var_i32(&mut self.generator)?;
        io.var_i32(&mut self.world_game_mode)?;
        io.bool(&mut self.hardcore)?;
        io.var_i32(&mut self.difficulty)?;
        io.block_pos(&mut self.world_spawn)?;
        io.bool(&mut self.achievements_disabled)?;
        io.var_i32(&mut self.editor_world_type)?;
        io.bool(&mut self.created_in_editor)?;
        io.bool(&mut self.exported_from_editor)?;
        io.i8(&mut self.editor_level_migration_version)?;
        io.var_i32(&mut self.day_cycle_lock_time)?;
        io.var_u32(&mut self.education_edition_offer)?;
        io.bool(&mut self.education_features_enabled)?;
        io.string(&mut self.education_product_id)?;
        io.f32(&mut self.rain_level)?;
        io.f32(&mut self.lightning_level)?;
        io.bool(&mut self.confirmed_platform_locked_content)?;
        io.bool(&mut self.multi_player_game)?;
        io.bool(&mut self.lan_broadcast_enabled)?;
        io.var_i32(&mut self.xbl_broadcast_mode)?;
        io.var_i32(&mut self.platform_broadcast_mode)?;
        io.bool(&mut self.commands_enabled)?;
        io.bool(&mut self.texture_pack_required)?;
        io.slice(&mut self.game_rules, |v, io| v.marshal(io))?;
        io.slice_u32(&mut self.experiments, Wire::marshal)?;
        io.bool(&mut self.experiments_previously_toggled)?;
        io.bool(&mut self.bonus_chest_enabled)?;
        io.bool(&mut self.start_with_map_enabled)?;
        io.u8(&mut self.player_permissions)?;
        io.i32(&mut self.server_chunk_tick_radius)?;
        io.bool(&mut self.has_locked_behaviour_pack)?;
        io.bool(&mut self.has_locked_texture_pack)?;
        io.bool(&mut self.from_locked_world_template)?;
        io.bool(&mut self.msa_gamer_tags_only)?;
        io.bool(&mut self.from_world_template)?;
        io.bool(&mut self.world_template_settings_locked)?;
        io.bool(&mut self.only_spawn_v1_villagers)?;
        io.bool(&mut self.persona_disabled)?;
        io.bool(&mut self.custom_skins_disabled)?;
        io.bool(&mut self.emote_chat_muted)?;
        io.string(&mut self.base_game_version)?;
        io.i32(&mut self.limited_world_width)?;
        io.i32(&mut self.limited_world_depth)?;
        io.bool(&mut self.new_nether)?;
        self.education_shared_resource_uri.marshal(io)?;
        io.optional(&mut self.force_experimental_gameplay, |v, io| io.bool(v))?;
        io.u8(&mut self.chat_restriction_level)?;
        io.bool(&mut self.disable_player_interactions)?;
        io.var_i32(&mut self.server_editor_connection_policy)?;
        io.bool(&mut self.allow_anonymous_block_drops_in_editor_worlds)?;
        io.string(&mut self.level_id)?;
        io.string(&mut self.world_name)?;
        io.string(&mut self.template_content_identity)?;
        io.bool(&mut self.trial)?;
        self.player_movement_settings.marshal(io)?;
        io.i64(&mut self.time)?;
        io.var_i32(&mut self.enchantment_seed)?;
        io.slice(&mut self.blocks, Wire::marshal)?;
        io.string(&mut self.multi_player_correlation_id)?;
        io.bool(&mut self.server_authoritative_inventory)?;
        io.string(&mut self.game_version)?;
        io.nbt(&mut self.property_data)?;
        io.u64(&mut self.server_block_state_checksum)?;
        io.uuid(&mut self.world_template_id)?;
        io.bool(&mut self.client_side_generation)?;
        io.bool(&mut self.use_block_network_id_hashes)?;
        io.bool(&mut self.server_authoritative_sound)?;
        io.optional(&mut self.server_join_information, Wire::marshal)?;
        io.string(&mut self.server_id)?;
        io.string(&mut self.scenario_id)?;
        io.string(&mut self.world_id)?;
        io.string(&mut self.owner_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StopSound {
    pub sound_name: String,
    pub stop_all: bool,
    pub stop_music_legacy: bool,
}
impl Wire for StopSound {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.sound_name)?;
        io.bool(&mut self.stop_all)?;
        io.bool(&mut self.stop_music_legacy)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureBlockUpdate {
    pub position: BlockPos,
    pub structure_name: String,
    pub filtered_structure_name: Option<String>,
    pub data_field: String,
    pub include_players: bool,
    pub show_bounding_box: bool,
    pub structure_block_type: i32,
    pub settings: StructureSettings,
    pub redstone_save_mode: u8,
    pub should_trigger: bool,
    pub waterlogged: bool,
    pub keep_structure_void: bool,
}
impl Wire for StructureBlockUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.string(&mut self.structure_name)?;
        io.optional(&mut self.filtered_structure_name, |v, io| io.string(v))?;
        io.string(&mut self.data_field)?;
        io.bool(&mut self.include_players)?;
        io.bool(&mut self.show_bounding_box)?;
        io.var_i32(&mut self.structure_block_type)?;
        self.settings.marshal(io)?;
        io.u8(&mut self.redstone_save_mode)?;
        io.bool(&mut self.should_trigger)?;
        io.bool(&mut self.waterlogged)?;
        io.bool(&mut self.keep_structure_void)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureTemplateDataRequest {
    pub structure_name: String,
    pub position: BlockPos,
    pub settings: StructureSettings,
    pub request_type: u8,
}
impl Wire for StructureTemplateDataRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.structure_name)?;
        io.block_pos(&mut self.position)?;
        self.settings.marshal(io)?;
        io.u8(&mut self.request_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureTemplateDataResponse {
    pub structure_name: String,
    pub success: bool,
    pub response_type: u8,
    pub structure_template: Compound,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubChunk {
    pub cache_enabled: bool,
    pub dimension: i32,
    pub position: SubChunkPos,
    pub sub_chunk_entries: Vec<SubChunkEntry>,
}
impl Wire for SubChunk {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.cache_enabled)?;
        io.var_i32(&mut self.dimension)?;
        io.sub_chunk_pos(&mut self.position)?;
        io.slice(&mut self.sub_chunk_entries, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubChunkRequest {
    pub dimension: i32,
    pub offsets: Vec<SubChunkOffset>,
    pub position: SubChunkPos,
}
impl Wire for SubChunkRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.dimension)?;
        io.slice(&mut self.offsets, Wire::marshal)?;
        io.sub_chunk_pos(&mut self.position)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubClientLogin {
    pub connection_request: Vec<u8>,
}
impl Wire for SubClientLogin {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.byte_slice(&mut self.connection_request)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyncActorProperty {
    pub property_data: Compound,
}
impl Wire for SyncActorProperty {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.nbt(&mut self.property_data)?;
        Ok(())
    }
}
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeItemActor {
    pub item_entity_runtime_id: u64,
    pub taker_entity_runtime_id: u64,
}
impl Wire for TakeItemActor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.item_entity_runtime_id)?;
        io.var_u64(&mut self.taker_entity_runtime_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Text {
    pub text_type: u8,
    pub needs_translation: bool,
    pub source_name: String,
    pub message: String,
    pub parameters: Vec<String>,
    pub queue: bool,
    pub xuid: String,
    pub platform_chat_id: String,
    pub filtered_message: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickingAreasLoadStatus {
    pub preload: bool,
}
impl Wire for TickingAreasLoadStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.preload)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastRequest {
    pub title: String,
    pub message: String,
}
impl Wire for ToastRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.title)?;
        io.string(&mut self.message)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transfer {
    pub address: String,
    pub port: u16,
    pub reload_world: bool,
    pub gathering_join_info: Option<GatheringJoinInfo>,
    pub ui_options: Option<TransferUIOptions>,
}
impl Wire for Transfer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.address)?;
        io.u16(&mut self.port)?;
        io.bool(&mut self.reload_world)?;
        io.optional(&mut self.gathering_join_info, Wire::marshal)?;
        io.optional(&mut self.ui_options, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimData {
    pub patterns: Vec<TrimPattern>,
    pub materials: Vec<TrimMaterial>,
}
impl Wire for TrimData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.patterns, Wire::marshal)?;
        io.slice(&mut self.materials, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnlockedRecipes {
    pub unlock_type: u32,
    pub recipes: Vec<String>,
}
impl Wire for UnlockedRecipes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.unlock_type)?;
        io.slice(&mut self.recipes, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAbilities {
    pub ability_data: AbilityData,
}
impl Wire for UpdateAbilities {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.ability_data.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAdventureSettings {
    pub no_pv_m: bool,
    pub no_mv_p: bool,
    pub immutable_world: bool,
    pub show_name_tags: bool,
    pub auto_jump: bool,
}
impl Wire for UpdateAdventureSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.no_pv_m)?;
        io.bool(&mut self.no_mv_p)?;
        io.bool(&mut self.immutable_world)?;
        io.bool(&mut self.show_name_tags)?;
        io.bool(&mut self.auto_jump)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAttributes {
    pub entity_runtime_id: u64,
    pub attributes: Vec<Attribute>,
    pub tick: u64,
}
impl Wire for UpdateAttributes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.slice(&mut self.attributes, Wire::marshal)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateBlock {
    pub position: BlockPos,
    pub new_block_runtime_id: u32,
    pub flags: u32,
    pub layer: u32,
}
impl Wire for UpdateBlock {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_u32(&mut self.new_block_runtime_id)?;
        io.var_u32(&mut self.flags)?;
        io.var_u32(&mut self.layer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateBlockSynced {
    pub position: BlockPos,
    pub new_block_runtime_id: u32,
    pub flags: u32,
    pub layer: u32,
    pub entity_unique_id: u64,
    pub transition_type: u64,
}
impl Wire for UpdateBlockSynced {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_u32(&mut self.new_block_runtime_id)?;
        io.var_u32(&mut self.flags)?;
        io.var_u32(&mut self.layer)?;
        io.var_u64(&mut self.entity_unique_id)?;
        io.var_u64(&mut self.transition_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateClientInputLocks {
    pub locks: u32,
}
impl Wire for UpdateClientInputLocks {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.locks)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateClientOptions {
    pub graphics_mode: Option<u8>,
    pub filter_profanity: Option<bool>,
}
impl Wire for UpdateClientOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.graphics_mode, |v, io| io.u8(v))?;
        io.optional(&mut self.filter_profanity, |v, io| io.bool(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateEquip {
    pub window_id: u8,
    pub window_type: u8,
    pub size: i32,
    pub entity_unique_id: i64,
    pub serialised_inventory_data: Vec<u8>,
}
impl Wire for UpdateEquip {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.window_type)?;
        io.var_i32(&mut self.size)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.bytes(&mut self.serialised_inventory_data)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdatePlayerGameType {
    pub game_type: i32,
    pub player_unique_id: i64,
    pub tick: u64,
}
impl Wire for UpdatePlayerGameType {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.game_type)?;
        io.var_i64(&mut self.player_unique_id)?;
        io.var_u64(&mut self.tick)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSoftEnum {
    pub enum_type: String,
    pub options: Vec<String>,
    pub action_type: u8,
}
impl Wire for UpdateSoftEnum {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.enum_type)?;
        io.slice(&mut self.options, |v, io| io.string(v))?;
        io.u8(&mut self.action_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSubChunkBlocks {
    pub position: BlockPos,
    pub blocks: Vec<BlockChangeEntry>,
    pub extra: Vec<BlockChangeEntry>,
}
impl Wire for UpdateSubChunkBlocks {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.slice(&mut self.blocks, Wire::marshal)?;
        io.slice(&mut self.extra, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTrade {
    pub window_id: u8,
    pub window_type: u8,
    pub size: i32,
    pub trade_tier: i32,
    pub villager_unique_id: i64,
    pub entity_unique_id: i64,
    pub display_name: String,
    pub new_trade_ui: bool,
    pub demand_based_prices: bool,
    pub serialised_offers: Vec<u8>,
}
impl Wire for UpdateTrade {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.window_type)?;
        io.var_i32(&mut self.size)?;
        io.var_i32(&mut self.trade_tier)?;
        io.var_i64(&mut self.villager_unique_id)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.string(&mut self.display_name)?;
        io.bool(&mut self.new_trade_ui)?;
        io.bool(&mut self.demand_based_prices)?;
        io.bytes(&mut self.serialised_offers)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VirtualContainerClose {
    pub session_id: u64,
    pub kind: u8,
    pub cause: u8,
}
impl Wire for VirtualContainerClose {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.session_id)?;
        io.u8(&mut self.kind)?;
        io.u8(&mut self.cause)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VirtualContainerOpen {
    pub window_id: u8,
    pub session_id: u64,
    pub title: String,
    pub content: Vec<ItemInstance>,
}
impl Wire for VirtualContainerOpen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.var_u64(&mut self.session_id)?;
        io.string(&mut self.title)?;
        io.slice(&mut self.content, |v, io| v.marshal(io))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelShapes {
    pub shapes: Vec<VoxelShape>,
    pub name_map: Vec<VoxelShapeNameEntry>,
    pub custom_shape_count: u16,
}
impl Wire for VoxelShapes {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.shapes, Wire::marshal)?;
        io.slice(&mut self.name_map, Wire::marshal)?;
        io.u16(&mut self.custom_shape_count)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerListEntry {
    pub action_type: u8,
    pub uuid: Uuid,
    pub entity_unique_id: i64,
    pub username: String,
    pub xuid: String,
    pub play_fab_id: String,
    pub platform_chat_id: String,
    pub build_platform: i32,
    pub skin: Skin,
    pub teacher: bool,
    pub host: bool,
    pub sub_client: bool,
    pub player_colour: Rgba,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerMovementSettings {
    pub rewind_history_size: i32,
    pub server_authoritative_block_breaking: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerBlockAction {
    pub action: i32,
    pub block_pos: BlockPos,
    pub face: i32,
}
impl Wire for PlayerBlockAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action)?;
        io.block_pos(&mut self.block_pos)?;
        io.var_i32(&mut self.face)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerArmourDamageEntry {
    pub armour_slot: i32,
    pub damage: i16,
}
impl Wire for PlayerArmourDamageEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.armour_slot)?;
        io.i16(&mut self.damage)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeleportData {
    pub teleport_cause: i32,
    pub teleport_source_entity_type: i32,
}
impl Wire for TeleportData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.teleport_cause)?;
        io.i32(&mut self.teleport_source_entity_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PotionContainerChangeRecipe {
    pub input_item_id: i32,
    pub reagent_item_id: i32,
    pub output_item_id: i32,
}
impl Wire for PotionContainerChangeRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.input_item_id)?;
        io.var_i32(&mut self.reagent_item_id)?;
        io.var_i32(&mut self.output_item_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PotionRecipe {
    pub input_potion_id: i32,
    pub input_potion_metadata: i32,
    pub reagent_item_id: i32,
    pub reagent_item_metadata: i32,
    pub output_potion_id: i32,
    pub output_potion_metadata: i32,
}
impl Wire for PotionRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.input_potion_id)?;
        io.var_i32(&mut self.input_potion_metadata)?;
        io.var_i32(&mut self.reagent_item_id)?;
        io.var_i32(&mut self.reagent_item_metadata)?;
        io.var_i32(&mut self.output_potion_id)?;
        io.var_i32(&mut self.output_potion_metadata)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecipeUnlockRequirement {
    pub context: i32,
    pub ingredients: Vec<ItemDescriptorCount>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapelessRecipe {
    pub recipe_id: String,
    pub input: Vec<ItemDescriptorCount>,
    pub output: Vec<ItemStack>,
    pub uuid: Uuid,
    pub block: String,
    pub priority: i32,
    pub unlock_requirement: Option<RecipeUnlockRequirement>,
    pub recipe_network_id: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserDataShapelessRecipe {
    pub shapeless_recipe: ShapelessRecipe,
}
impl Wire for UserDataShapelessRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.shapeless_recipe.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapelessChemistryRecipe {
    pub shapeless_recipe: ShapelessRecipe,
}
impl Wire for ShapelessChemistryRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.shapeless_recipe.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapedRecipe {
    pub recipe_id: String,
    pub width: i32,
    pub height: i32,
    pub input: Vec<ItemDescriptorCount>,
    pub output: Vec<ItemStack>,
    pub uuid: Uuid,
    pub block: String,
    pub priority: i32,
    pub assume_symmetry: bool,
    pub unlock_requirement: Option<RecipeUnlockRequirement>,
    pub recipe_network_id: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapedChemistryRecipe {
    pub shaped_recipe: ShapedRecipe,
}
impl Wire for ShapedChemistryRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.shaped_recipe.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiRecipe {
    pub uuid: Uuid,
    pub recipe_network_id: u32,
}
impl Wire for MultiRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmithingTransformRecipe {
    pub recipe_network_id: u32,
    pub recipe_id: String,
    pub template: ItemDescriptorCount,
    pub base: ItemDescriptorCount,
    pub addition: ItemDescriptorCount,
    pub result: ItemStack,
    pub block: String,
}
impl Wire for SmithingTransformRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        self.template.marshal(io)?;
        self.base.marshal(io)?;
        self.addition.marshal(io)?;
        self.result.marshal(io)?;
        io.string(&mut self.block)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmithingTrimRecipe {
    pub recipe_network_id: u32,
    pub recipe_id: String,
    pub template: ItemDescriptorCount,
    pub base: ItemDescriptorCount,
    pub addition: ItemDescriptorCount,
    pub block: String,
}
impl Wire for SmithingTrimRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        self.template.marshal(io)?;
        self.base.marshal(io)?;
        self.addition.marshal(io)?;
        io.string(&mut self.block)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexturePackInfo {
    pub uuid: Uuid,
    pub version: String,
    pub size: u64,
    pub content_key: String,
    pub sub_pack_name: String,
    pub content_identity: String,
    pub has_scripts: bool,
    pub addon_pack: bool,
    pub rtx_enabled: bool,
    pub download_url: String,
}
impl Wire for TexturePackInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.version)?;
        io.u64(&mut self.size)?;
        io.string(&mut self.content_key)?;
        io.string(&mut self.sub_pack_name)?;
        io.string(&mut self.content_identity)?;
        io.bool(&mut self.has_scripts)?;
        io.bool(&mut self.addon_pack)?;
        io.bool(&mut self.rtx_enabled)?;
        io.string(&mut self.download_url)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackResourcePack {
    pub uuid: String,
    pub version: String,
    pub sub_pack_name: String,
}
impl Wire for StackResourcePack {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.string(&mut self.version)?;
        io.string(&mut self.sub_pack_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackURL {
    pub uuid_version: String,
    pub url: String,
}
impl Wire for PackURL {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid_version)?;
        io.string(&mut self.url)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackSetting {
    pub name: String,
    pub value: Value,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoreboardEntry {
    pub entry_id: i64,
    pub objective_name: String,
    pub score: i32,
    pub identity_type: u8,
    pub entity_unique_id: i64,
    pub display_name: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoreboardIdentityEntry {
    pub entry_id: i64,
    pub entity_unique_id: Option<i64>,
}
impl Wire for ScoreboardIdentityEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entry_id)?;
        io.optional(&mut self.entity_unique_id, |v, io| io.var_i64(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GatheringJoinInfo {
    pub experience_id: Uuid,
    pub experience_name: String,
    pub experience_world_id: Option<Uuid>,
    pub experience_world_name: Option<String>,
    pub creator_id: String,
    pub target_id: Option<Uuid>,
    pub scenario_id: Option<String>,
    pub server_id: Option<String>,
}
impl Wire for GatheringJoinInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.experience_id)?;
        io.string(&mut self.experience_name)?;
        io.optional(&mut self.experience_world_id, |v, io| io.uuid(v))?;
        io.optional(&mut self.experience_world_name, |v, io| io.string(v))?;
        io.string(&mut self.creator_id)?;
        io.optional(&mut self.target_id, |v, io| io.uuid(v))?;
        io.optional(&mut self.scenario_id, |v, io| io.string(v))?;
        io.optional(&mut self.server_id, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoreEntryPointInfo {
    pub store_id: String,
    pub store_name: String,
}
impl Wire for StoreEntryPointInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.store_id)?;
        io.string(&mut self.store_name)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PresenceInfo {
    pub rich_presence_id: Option<String>,
}
impl Wire for PresenceInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.rich_presence_id, |v, io| io.string(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ManagedChatJoinInfo {
    pub enabled: bool,
}
impl Wire for ManagedChatJoinInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerJoinInformation {
    pub gathering_join_info: Option<GatheringJoinInfo>,
    pub store_entry_point_info: Option<StoreEntryPointInfo>,
    pub presence_info: Option<PresenceInfo>,
    pub managed_chat_join_info: Option<ManagedChatJoinInfo>,
}
impl Wire for ServerJoinInformation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.gathering_join_info, Wire::marshal)?;
        io.optional(&mut self.store_entry_point_info, Wire::marshal)?;
        io.optional(&mut self.presence_info, Wire::marshal)?;
        io.optional(&mut self.managed_chat_join_info, Wire::marshal)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LastShape {}
impl Wire for LastShape {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineShape {
    pub line_end_location: Vec3,
}
impl Wire for LineShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.line_end_location)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextShape {
    pub text: String,
    pub use_rotation: bool,
    pub background_colour: Option<Rgba>,
    pub line_gap_height: f32,
    pub depth_test: bool,
    pub show_backface: bool,
    pub show_backface_text: bool,
}
impl Wire for TextShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.text)?;
        io.bool(&mut self.use_rotation)?;
        io.optional(&mut self.background_colour, |v, io| io.be_argb(v))?;
        io.f32(&mut self.line_gap_height)?;
        io.bool(&mut self.depth_test)?;
        io.bool(&mut self.show_backface)?;
        io.bool(&mut self.show_backface_text)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxShape {
    pub box_bound: Vec3,
}
impl Wire for BoxShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.box_bound)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SphereShape {
    pub segments: u8,
}
impl Wire for SphereShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.segments)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArrowShape {
    pub arrow_end_location: Option<Vec3>,
    pub arrow_head_length: Option<f32>,
    pub arrow_head_radius: Option<f32>,
    pub segments: Option<u8>,
}
impl Wire for ArrowShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.arrow_end_location, |v, io| io.vec3(v))?;
        io.optional(&mut self.arrow_head_length, |v, io| io.f32(v))?;
        io.optional(&mut self.arrow_head_radius, |v, io| io.f32(v))?;
        io.optional(&mut self.segments, |v, io| io.u8(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CylinderShape {
    pub radius_x: Vec2,
    pub radius_z: Vec2,
    pub height: f32,
    pub num_segments: u8,
}
impl Wire for CylinderShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec2(&mut self.radius_x)?;
        io.vec2(&mut self.radius_z)?;
        io.f32(&mut self.height)?;
        io.u8(&mut self.num_segments)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PyramidShape {
    pub width: f32,
    pub depth: Option<f32>,
    pub height: f32,
}
impl Wire for PyramidShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.width)?;
        io.optional(&mut self.depth, |v, io| io.f32(v))?;
        io.f32(&mut self.height)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EllipsoidShape {
    pub radii: Vec3,
    pub segments_per_axis: u8,
}
impl Wire for EllipsoidShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec3(&mut self.radii)?;
        io.u8(&mut self.segments_per_axis)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConeShape {
    pub radii: Vec2,
    pub height: f32,
    pub num_segments: u8,
}
impl Wire for ConeShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.vec2(&mut self.radii)?;
        io.f32(&mut self.height)?;
        io.u8(&mut self.num_segments)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrimitiveShape {
    pub network_id: u64,
    pub dimension_id: Option<i32>,
    pub attached_to_entity_id: Option<i64>,
    pub kind: Option<u8>,
    pub location: Option<Vec3>,
    pub scale: Option<f32>,
    pub rotation: Option<Vec3>,
    pub total_time_left: Option<f32>,
    pub max_render_distance: Option<f32>,
    pub colour: Option<Rgba>,
    pub extra_shape_data: ShapeData,
}
impl Wire for PrimitiveShape {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.network_id)?;
        io.optional(&mut self.kind, |v, io| io.u8(v))?;
        io.optional(&mut self.location, |v, io| io.vec3(v))?;
        io.optional(&mut self.scale, |v, io| io.f32(v))?;
        io.optional(&mut self.rotation, |v, io| io.vec3(v))?;
        io.optional(&mut self.total_time_left, |v, io| io.f32(v))?;
        io.optional(&mut self.max_render_distance, |v, io| io.f32(v))?;
        io.optional(&mut self.colour, |v, io| io.be_argb(v))?;
        io.optional(&mut self.dimension_id, |v, io| io.var_i32(v))?;
        io.optional(&mut self.attached_to_entity_id, |v, io| io.var_i64(v))?;
        self.extra_shape_data.marshal(io)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skin {
    pub skin_id: String,
    pub skin_resource_patch: Vec<u8>,
    pub skin_image_width: u32,
    pub skin_image_height: u32,
    pub skin_data: Vec<u8>,
    pub animations: Vec<SkinAnimation>,
    pub cape_image_width: u32,
    pub cape_image_height: u32,
    pub cape_data: Vec<u8>,
    pub skin_geometry: Vec<u8>,
    pub animation_data: Vec<u8>,
    pub geometry_data_engine_version: Vec<u8>,
    pub premium_skin: bool,
    pub persona_skin: bool,
    pub persona_cape_on_classic_skin: bool,
    pub primary_user: bool,
    pub cape_id: String,
    pub full_id: String,
    pub skin_colour: Rgba,
    pub arm_size: u8,
    pub persona_pieces: Vec<PersonaPiece>,
    pub piece_tint_colours: Vec<PersonaPieceTintColour>,
    pub trusted: Option<bool>,
    pub override_appearance: bool,
    pub profile_hash: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinAnimation {
    pub image_width: u32,
    pub image_height: u32,
    pub image_data: Vec<u8>,
    pub animation_type: u32,
    pub frame_count: f32,
    pub expression_type: u32,
}
impl Wire for SkinAnimation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.image_width)?;
        io.u32(&mut self.image_height)?;
        io.byte_slice(&mut self.image_data)?;
        io.var_u32(&mut self.animation_type)?;
        io.f32(&mut self.frame_count)?;
        io.var_u32(&mut self.expression_type)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PersonaPiece {
    pub piece_id: String,
    pub piece_type: u32,
    pub pack_id: Uuid,
    pub default_value: bool,
    pub product_id: String,
}
impl Wire for PersonaPiece {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.piece_id)?;
        io.u32(&mut self.piece_type)?;
        io.uuid(&mut self.pack_id)?;
        io.bool(&mut self.default_value)?;
        io.string(&mut self.product_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PersonaPieceTintColour {
    pub piece_type: String,
    pub colours: [Rgba; 4],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundDataUpdate {
    pub kind: u8,
    pub volume: f32,
    pub pitch: f32,
    pub duration: f32,
    pub target_volume: f32,
    pub seconds: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundAttachOptions {
    pub entity_runtime_id: u64,
}
impl Wire for SoundAttachOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureSettings {
    pub palette_name: String,
    pub ignore_entities: bool,
    pub ignore_blocks: bool,
    pub allow_non_ticking_chunks: bool,
    pub size: BlockPos,
    pub offset: BlockPos,
    pub last_editing_player_unique_id: i64,
    pub rotation: u8,
    pub mirror: u8,
    pub animation_mode: u8,
    pub animation_duration: f32,
    pub integrity: f32,
    pub seed: u32,
    pub pivot: Vec3,
}
impl Wire for StructureSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.palette_name)?;
        io.bool(&mut self.ignore_entities)?;
        io.bool(&mut self.ignore_blocks)?;
        io.bool(&mut self.allow_non_ticking_chunks)?;
        io.block_pos(&mut self.size)?;
        io.block_pos(&mut self.offset)?;
        io.var_i64(&mut self.last_editing_player_unique_id)?;
        io.u8(&mut self.rotation)?;
        io.u8(&mut self.mirror)?;
        io.u8(&mut self.animation_mode)?;
        io.f32(&mut self.animation_duration)?;
        io.f32(&mut self.integrity)?;
        io.u32(&mut self.seed)?;
        io.vec3(&mut self.pivot)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubChunkEntry {
    pub offset: SubChunkOffset,
    pub result: u8,
    pub raw_payload: Option<Vec<u8>>,
    pub height_map_type: u8,
    pub height_map_data: Option<HeightMap>,
    pub render_height_map_type: u8,
    pub render_height_map_data: Option<HeightMap>,
    pub blob_hash: Option<u64>,
}
impl Wire for SubChunkEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.offset.marshal(io)?;
        io.u8(&mut self.result)?;
        io.optional(&mut self.raw_payload, |v, io| io.byte_slice(v))?;
        io.u8(&mut self.height_map_type)?;
        io.optional(&mut self.height_map_data, Wire::marshal)?;
        io.u8(&mut self.render_height_map_type)?;
        io.optional(&mut self.render_height_map_data, Wire::marshal)?;
        io.optional(&mut self.blob_hash, |v, io| io.u64(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransferUIOptions {
    pub title_text: Option<String>,
    pub body_text: Option<String>,
    pub title_visible: Option<bool>,
    pub body_visible: Option<bool>,
    pub cancel_button_text: Option<String>,
    pub cancel_button_visible: Option<bool>,
    pub cancel_button_delay_seconds: Option<f32>,
}
impl Wire for TransferUIOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.title_text, |v, io| io.string(v))?;
        io.optional(&mut self.body_text, |v, io| io.string(v))?;
        io.optional(&mut self.title_visible, |v, io| io.bool(v))?;
        io.optional(&mut self.body_visible, |v, io| io.bool(v))?;
        io.optional(&mut self.cancel_button_text, |v, io| io.string(v))?;
        io.optional(&mut self.cancel_button_visible, |v, io| io.bool(v))?;
        io.optional(&mut self.cancel_button_delay_seconds, |v, io| io.f32(v))?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimPattern {
    pub item_name: String,
    pub pattern_id: String,
}
impl Wire for TrimPattern {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.item_name)?;
        io.string(&mut self.pattern_id)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimMaterial {
    pub material_id: String,
    pub colour: String,
    pub item_name: String,
}
impl Wire for TrimMaterial {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.material_id)?;
        io.string(&mut self.colour)?;
        io.string(&mut self.item_name)?;
        Ok(())
    }
}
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DimensionDefinition {
    pub name: String,
    pub minimum_y: i32,
    pub height_range: i32,
    pub generator: i32,
    pub dimension_type: i32,
    pub pack_id: Uuid,
    pub default_biome: String,
    pub cloud_height: i32,
    pub render_clouds: bool,
}
impl Wire for DimensionDefinition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.var_i32(&mut self.minimum_y)?;
        io.var_i32(&mut self.height_range)?;
        io.var_i32(&mut self.generator)?;
        io.var_i32(&mut self.dimension_type)?;
        io.uuid(&mut self.pack_id)?;
        io.string(&mut self.default_biome)?;
        io.var_i32(&mut self.cloud_height)?;
        io.bool(&mut self.render_clouds)?;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenerationFeature {
    pub name: String,
    pub json: Vec<u8>,
}
impl Wire for GenerationFeature {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.byte_slice(&mut self.json)?;
        Ok(())
    }
}
