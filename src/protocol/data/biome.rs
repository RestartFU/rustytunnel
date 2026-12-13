use crate::protocol::*;

pub mod constants {
    pub const BIOME_EXPRESSION_OP_UNKNOWN: i32 = -1;
    pub const BIOME_EXPRESSION_OP_LEFT_BRACE: i32 = 0;
    pub const BIOME_EXPRESSION_OP_RIGHT_BRACE: i32 = 1;
    pub const BIOME_EXPRESSION_OP_LEFT_BRACKET: i32 = 2;
    pub const BIOME_EXPRESSION_OP_RIGHT_BRACKET: i32 = 3;
    pub const BIOME_EXPRESSION_OP_LEFT_PARENTHESIS: i32 = 4;
    pub const BIOME_EXPRESSION_OP_RIGHT_PARENTHESIS: i32 = 5;
    pub const BIOME_EXPRESSION_OP_NEGATE: i32 = 6;
    pub const BIOME_EXPRESSION_OP_LOGICAL_NOT: i32 = 7;
    pub const BIOME_EXPRESSION_OP_ABS: i32 = 8;
    pub const BIOME_EXPRESSION_OP_ADD: i32 = 9;
    pub const BIOME_EXPRESSION_OP_ACOS: i32 = 10;
    pub const BIOME_EXPRESSION_OP_ASIN: i32 = 11;
    pub const BIOME_EXPRESSION_OP_ATAN: i32 = 12;
    pub const BIOME_EXPRESSION_OP_ATAN2: i32 = 13;
    pub const BIOME_EXPRESSION_OP_CEIL: i32 = 14;
    pub const BIOME_EXPRESSION_OP_CLAMP: i32 = 15;
    pub const BIOME_EXPRESSION_OP_COPY_SIGN: i32 = 16;
    pub const BIOME_EXPRESSION_COS: i32 = 17;
    pub const BIOME_EXPRESSION_DIE_ROLL: i32 = 18;
    pub const BIOME_EXPRESSION_DIE_ROLL_INT: i32 = 19;
    pub const BIOME_EXPRESSION_DIV: i32 = 20;
    pub const BIOME_EXPRESSION_EXP: i32 = 21;
    pub const BIOME_EXPRESSION_FLOOR: i32 = 22;
    pub const BIOME_EXPRESSION_HERMITE_BLEND: i32 = 23;
    pub const BIOME_EXPRESSION_LERP: i32 = 24;
    pub const BIOME_EXPRESSION_LERP_ROTATE: i32 = 25;
    pub const BIOME_EXPRESSION_LN: i32 = 26;
    pub const BIOME_EXPRESSION_MAX: i32 = 27;
    pub const BIOME_EXPRESSION_MIN: i32 = 28;
    pub const BIOME_EXPRESSION_MIN_ANGLE: i32 = 29;
    pub const BIOME_EXPRESSION_MOD: i32 = 30;
    pub const BIOME_EXPRESSION_MUL: i32 = 31;
    pub const BIOME_EXPRESSION_POW: i32 = 32;
    pub const BIOME_EXPRESSION_RANDOM: i32 = 33;
    pub const BIOME_EXPRESSION_RANDOM_INT: i32 = 34;
    pub const BIOME_EXPRESSION_ROUND: i32 = 35;
    pub const BIOME_EXPRESSION_SIN: i32 = 36;
    pub const BIOME_EXPRESSION_SIGN: i32 = 37;
    pub const BIOME_EXPRESSION_SQRT: i32 = 38;
    pub const BIOME_EXPRESSION_TRUNC: i32 = 39;
    pub const BIOME_EXPRESSION_QUERY_FUNCTION: i32 = 40;
    pub const BIOME_EXPRESSION_ARRAY_VARIABLE: i32 = 41;
    pub const BIOME_EXPRESSION_CONTEXT_VARIABLE: i32 = 42;
    pub const BIOME_EXPRESSION_ENTITY_VARIABLE: i32 = 43;
    pub const BIOME_EXPRESSION_TEMP_VARIABLE: i32 = 44;
    pub const BIOME_EXPRESSION_MEMBER_ACCESSOR: i32 = 45;
    pub const BIOME_EXPRESSION_HASHED_STRING_HASH: i32 = 46;
    pub const BIOME_EXPRESSION_GEOMETRY_VARIABLE: i32 = 47;
    pub const BIOME_EXPRESSION_MATERIAL_VARIABLE: i32 = 48;
    pub const BIOME_EXPRESSION_TEXTURE_VARIABLE: i32 = 49;
    pub const BIOME_EXPRESSION_LESS_THAN: i32 = 50;
    pub const BIOME_EXPRESSION_LESS_EQUAL: i32 = 51;
    pub const BIOME_EXPRESSION_GREATER_EQUAL: i32 = 52;
    pub const BIOME_EXPRESSION_GREATER_THAN: i32 = 53;
    pub const BIOME_EXPRESSION_LOGICAL_EQUAL: i32 = 54;
    pub const BIOME_EXPRESSION_LOGICAL_NOT_EQUAL: i32 = 55;
    pub const BIOME_EXPRESSION_LOGICAL_OR: i32 = 56;
    pub const BIOME_EXPRESSION_LOGICAL_AND: i32 = 57;
    pub const BIOME_EXPRESSION_NULL_COALESCING: i32 = 58;
    pub const BIOME_EXPRESSION_CONDITIONAL: i32 = 59;
    pub const BIOME_EXPRESSION_CONDITIONAL_ELSE: i32 = 60;
    pub const BIOME_EXPRESSION_FLOAT: i32 = 61;
    pub const BIOME_EXPRESSION_PI: i32 = 62;
    pub const BIOME_EXPRESSION_ARRAY: i32 = 63;
    pub const BIOME_EXPRESSION_GEOMETRY: i32 = 64;
    pub const BIOME_EXPRESSION_MATERIAL: i32 = 65;
    pub const BIOME_EXPRESSION_TEXTURE: i32 = 66;
    pub const BIOME_EXPRESSION_LOOP: i32 = 67;
    pub const BIOME_EXPRESSION_FOR_EACH: i32 = 68;
    pub const BIOME_EXPRESSION_BREAK: i32 = 69;
    pub const BIOME_EXPRESSION_CONTINUE: i32 = 70;
    pub const BIOME_EXPRESSION_ASSIGNMENT: i32 = 71;
    pub const BIOME_EXPRESSION_POINTER: i32 = 72;
    pub const BIOME_EXPRESSION_SEMICOLON: i32 = 73;
    pub const BIOME_EXPRESSION_RETURN: i32 = 74;
    pub const BIOME_EXPRESSION_COMMA: i32 = 75;
    pub const BIOME_EXPRESSION_THIS: i32 = 76;
    pub const BIOME_EXPRESSION_NON_EVALUATED_ARRAY: i32 = 77;
    pub const BIOME_EXPRESSION_INVERSE_LERP: i32 = 78;
    pub const BIOME_EXPRESSION_EASE_IN_QUAD: i32 = 79;
    pub const BIOME_EXPRESSION_EASE_OUT_QUAD: i32 = 80;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_QUAD: i32 = 81;
    pub const BIOME_EXPRESSION_EASE_IN_CUBIC: i32 = 82;
    pub const BIOME_EXPRESSION_EASE_OUT_CUBIC: i32 = 83;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_CUBIC: i32 = 84;
    pub const BIOME_EXPRESSION_EASE_IN_QUART: i32 = 85;
    pub const BIOME_EXPRESSION_EASE_OUT_QUART: i32 = 86;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_QUART: i32 = 87;
    pub const BIOME_EXPRESSION_EASE_IN_QUINT: i32 = 88;
    pub const BIOME_EXPRESSION_EASE_OUT_QUINT: i32 = 89;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_QUINT: i32 = 90;
    pub const BIOME_EXPRESSION_EASE_IN_SINE: i32 = 91;
    pub const BIOME_EXPRESSION_EASE_OUT_SINE: i32 = 92;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_SINE: i32 = 93;
    pub const BIOME_EXPRESSION_EASE_IN_EXPO: i32 = 94;
    pub const BIOME_EXPRESSION_EASE_OUT_EXPO: i32 = 95;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_EXPO: i32 = 96;
    pub const BIOME_EXPRESSION_EASE_IN_CIRC: i32 = 97;
    pub const BIOME_EXPRESSION_EASE_OUT_CIRC: i32 = 98;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_CIRC: i32 = 99;
    pub const BIOME_EXPRESSION_EASE_IN_BOUNCE: i32 = 100;
    pub const BIOME_EXPRESSION_EASE_OUT_BOUNCE: i32 = 101;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_BOUNCE: i32 = 102;
    pub const BIOME_EXPRESSION_EASE_IN_BACK: i32 = 103;
    pub const BIOME_EXPRESSION_EASE_OUT_BACK: i32 = 104;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_BACK: i32 = 105;
    pub const BIOME_EXPRESSION_EASE_IN_ELASTIC: i32 = 106;
    pub const BIOME_EXPRESSION_EASE_OUT_ELASTIC: i32 = 107;
    pub const BIOME_EXPRESSION_EASE_IN_OUT_ELASTIC: i32 = 108;
    pub const BIOME_EXPRESSION_COUNT: i32 = 109;
    pub const BIOME_COORDINATE_EVALUATION_ORDER_XYZ: i32 = 0;
    pub const BIOME_COORDINATE_EVALUATION_ORDER_XZY: i32 = 1;
    pub const BIOME_COORDINATE_EVALUATION_ORDER_YXZ: i32 = 2;
    pub const BIOME_COORDINATE_EVALUATION_ORDER_YZX: i32 = 3;
    pub const BIOME_COORDINATE_EVALUATION_ORDER_ZXY: i32 = 4;
    pub const BIOME_COORDINATE_EVALUATION_ORDER_ZYX: i32 = 5;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_SINGLE_VALUED: i32 = 0;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_UNIFORM: i32 = 1;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_GAUSSIAN: i32 = 2;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_INVERSE_GAUSSIAN: i32 = 3;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_FIXED_GRID: i32 = 4;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_JITTERED_GRID: i32 = 5;
    pub const BIOME_RANDOM_DISTRIBUTION_TYPE_TRIANGLE: i32 = 6;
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

impl Wire for BiomeDefinition {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i16(&mut self.name_index)?;
        io.i16(&mut self.biome_id)?;
        io.f32(&mut self.temperature)?;
        io.f32(&mut self.downfall)?;
        io.f32(&mut self.foliage_snow)?;
        io.f32(&mut self.depth)?;
        io.f32(&mut self.scale)?;
        io.i32(&mut self.map_water_colour)?;
        io.bool(&mut self.rain)?;
        io.optional(&mut self.tags, |v, io| io.slice(v, |x, io| io.u16(x)))?;
        io.optional(&mut self.chunk_generation, Wire::marshal)?;
        Ok(())
    }
}

impl Wire for BiomeChunkGeneration {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.climate, Wire::marshal)?;
        io.optional(&mut self.consolidated_features, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.optional(&mut self.mountain_parameters, Wire::marshal)?;
        io.optional(&mut self.surface_material_adjustments, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.optional(&mut self.overworld_rules, Wire::marshal)?;
        io.optional(&mut self.multi_noise_rules, Wire::marshal)?;
        io.optional(&mut self.legacy_rules, |v, io| io.slice(v, Wire::marshal))?;
        io.optional(&mut self.replacements_data, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.optional(&mut self.village_type, |v, io| io.u8(v))?;
        io.optional(&mut self.surface_builder, Wire::marshal)?;
        io.optional(&mut self.subsurface_builder, Wire::marshal)?;
        Ok(())
    }
}
