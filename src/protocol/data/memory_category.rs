use crate::protocol::*;

pub mod constants {
    pub const MEMORY_CATEGORY_UNKNOWN: i32 = 0;
    pub const MEMORY_CATEGORY_INVALID_SIZE_UNKNOWN: i32 = 1;
    pub const MEMORY_CATEGORY_ACTOR: i32 = 2;
    pub const MEMORY_CATEGORY_ACTOR_ANIMATION: i32 = 3;
    pub const MEMORY_CATEGORY_ACTOR_RENDERING: i32 = 4;
    pub const MEMORY_CATEGORY_BLOCK_TICKING_QUEUES: i32 = 5;
    pub const MEMORY_CATEGORY_BIOME_STORAGE: i32 = 6;
    pub const MEMORY_CATEGORY_BLOBS: i32 = 7;
    pub const MEMORY_CATEGORY_CEREAL: i32 = 8;
    pub const MEMORY_CATEGORY_CIRCUIT_SYSTEM: i32 = 9;
    pub const MEMORY_CATEGORY_CLIENT: i32 = 10;
    pub const MEMORY_CATEGORY_COMMANDS: i32 = 11;
    pub const MEMORY_CATEGORY_DB_STORAGE: i32 = 12;
    pub const MEMORY_CATEGORY_DEBUG: i32 = 13;
    pub const MEMORY_CATEGORY_DOCUMENTATION: i32 = 14;
    pub const MEMORY_CATEGORY_ECS_SYSTEMS: i32 = 15;
    pub const MEMORY_CATEGORY_FMOD: i32 = 16;
    pub const MEMORY_CATEGORY_FONTS: i32 = 17;
    pub const MEMORY_CATEGORY_IM_GUI: i32 = 18;
    pub const MEMORY_CATEGORY_INPUT: i32 = 19;
    pub const MEMORY_CATEGORY_JSON_UI: i32 = 20;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_FACTORY_JSON: i32 = 21;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE: i32 = 22;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_CONTROL_ELEMENT: i32 = 23;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_DATA_BINDING: i32 = 24;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_FOCUS: i32 = 25;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_LAYOUT: i32 = 26;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_OTHER: i32 = 27;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_SPRITE: i32 = 28;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_TEXT: i32 = 29;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_POPULATE_TTS: i32 = 30;
    pub const MEMORY_CATEGORY_JSON_UI_CONTROL_TREE_VISIBILITY: i32 = 31;
    pub const MEMORY_CATEGORY_JSON_UI_CREATE_UI: i32 = 32;
    pub const MEMORY_CATEGORY_JSON_UI_DEFS: i32 = 33;
    pub const MEMORY_CATEGORY_JSON_UI_LAYOUT_MANAGER: i32 = 34;
    pub const MEMORY_CATEGORY_JSON_UI_LAYOUT_MANAGER_REMOVE_DEPENDENCIES: i32 = 35;
    pub const MEMORY_CATEGORY_JSON_UI_LAYOUT_MANAGER_INIT_VARIABLE: i32 = 36;
    pub const MEMORY_CATEGORY_LANGUAGES: i32 = 37;
    pub const MEMORY_CATEGORY_LEVEL: i32 = 38;
    pub const MEMORY_CATEGORY_LEVEL_STRUCTURES: i32 = 39;
    pub const MEMORY_CATEGORY_LEVEL_CHUNK: i32 = 40;
    pub const MEMORY_CATEGORY_LEVEL_CHUNK_GEN: i32 = 41;
    pub const MEMORY_CATEGORY_LEVEL_CHUNK_GEN_THREAD_LOCAL: i32 = 42;
    pub const MEMORY_CATEGORY_LIGHT_VOLUME_MANAGER: i32 = 43;
    pub const MEMORY_CATEGORY_NETWORK: i32 = 44;
    pub const MEMORY_CATEGORY_MARKETPLACE: i32 = 45;
    pub const MEMORY_CATEGORY_MATERIAL_DRAGON_COMPILED_DEFINITION: i32 = 46;
    pub const MEMORY_CATEGORY_MATERIAL_DRAGON_MATERIAL: i32 = 47;
    pub const MEMORY_CATEGORY_MATERIAL_DRAGON_RESOURCE: i32 = 48;
    pub const MEMORY_CATEGORY_MATERIAL_DRAGON_UNIFORM_MAP: i32 = 49;
    pub const MEMORY_CATEGORY_MATERIAL_RENDER_MATERIAL: i32 = 50;
    pub const MEMORY_CATEGORY_MATERIAL_RENDER_MATERIAL_GROUP: i32 = 51;
    pub const MEMORY_CATEGORY_MATERIAL_VARIATION_MANAGER: i32 = 52;
    pub const MEMORY_CATEGORY_MOLANG: i32 = 53;
    pub const MEMORY_CATEGORY_ORE_UI: i32 = 54;
    pub const MEMORY_CATEGORY_ORE_UI_CLIENT: i32 = 55;
    pub const MEMORY_CATEGORY_PERSONA_PIECES: i32 = 56;
    pub const MEMORY_CATEGORY_PERSONA_ANIMATIONS: i32 = 57;
    pub const MEMORY_CATEGORY_PERSONA_CHARACTERS: i32 = 58;
    pub const MEMORY_CATEGORY_PERSONA_SKIN_PACKS: i32 = 59;
    pub const MEMORY_CATEGORY_PERSONA_REPO: i32 = 60;
    pub const MEMORY_CATEGORY_PLAYER: i32 = 61;
    pub const MEMORY_CATEGORY_RENDER_CHUNK: i32 = 62;
    pub const MEMORY_CATEGORY_RENDER_CHUNK_INDEX_BUFFER: i32 = 63;
    pub const MEMORY_CATEGORY_RENDER_CHUNK_VERTEX_BUFFER: i32 = 64;
    pub const MEMORY_CATEGORY_RENDERING: i32 = 65;
    pub const MEMORY_CATEGORY_RENDERING_BGFX_INIT: i32 = 66;
    pub const MEMORY_CATEGORY_RENDERING_BGFX_START_FRAME: i32 = 67;
    pub const MEMORY_CATEGORY_RENDERING_BLOCK_TESSELLATOR: i32 = 68;
    pub const MEMORY_CATEGORY_RENDERING_END_FRAME: i32 = 69;
    pub const MEMORY_CATEGORY_RENDERING_GRAPHICS_TASKS_INIT: i32 = 70;
    pub const MEMORY_CATEGORY_RENDERING_LIBRARY: i32 = 71;
    pub const MEMORY_CATEGORY_RENDERING_POLYGON_OPERATOR_POOL: i32 = 72;
    pub const MEMORY_CATEGORY_RENDERING_PBR_TEXTURE_DATA: i32 = 73;
    pub const MEMORY_CATEGORY_RENDERING_RENDER_REGISTRY: i32 = 74;
    pub const MEMORY_CATEGORY_RENDERING_SETUP: i32 = 75;
    pub const MEMORY_CATEGORY_RENDERING_VERTICES: i32 = 76;
    pub const MEMORY_CATEGORY_REQUEST_LOG: i32 = 77;
    pub const MEMORY_CATEGORY_RESOURCE_PACKS: i32 = 78;
    pub const MEMORY_CATEGORY_SOUND: i32 = 79;
    pub const MEMORY_CATEGORY_SUB_CHUNK_BIOME_DATA: i32 = 80;
    pub const MEMORY_CATEGORY_SUB_CHUNK_BLOCK_DATA: i32 = 81;
    pub const MEMORY_CATEGORY_SUB_CHUNK_LIGHT_DATA: i32 = 82;
    pub const MEMORY_CATEGORY_TEXTURES: i32 = 83;
    pub const MEMORY_CATEGORY_WEATHER_RENDERER: i32 = 84;
    pub const MEMORY_CATEGORY_WORLD_GENERATOR: i32 = 85;
    pub const MEMORY_CATEGORY_TASKS: i32 = 86;
    pub const MEMORY_CATEGORY_TEST: i32 = 87;
    pub const MEMORY_CATEGORY_TEST_LOAD_TEST_TAGS: i32 = 88;
    pub const MEMORY_CATEGORY_SCRIPTING: i32 = 89;
    pub const MEMORY_CATEGORY_SCRIPTING_RUNTIME: i32 = 90;
    pub const MEMORY_CATEGORY_SCRIPTING_CONTEXT: i32 = 91;
    pub const MEMORY_CATEGORY_SCRIPTING_CONTEXT_BINDINGS_MC: i32 = 92;
    pub const MEMORY_CATEGORY_SCRIPTING_CONTEXT_BINDINGS_GT: i32 = 93;
    pub const MEMORY_CATEGORY_SCRIPTING_CONTEXT_RUN: i32 = 94;
    pub const MEMORY_CATEGORY_DATA_DRIVEN_UI: i32 = 95;
    pub const MEMORY_CATEGORY_DATA_DRIVEN_UI_DEFS: i32 = 96;
    pub const MEMORY_CATEGORY_GAMEFACE: i32 = 97;
    pub const MEMORY_CATEGORY_GAMEFACE_SYSTEM: i32 = 98;
    pub const MEMORY_CATEGORY_GAMEFACE_DOM: i32 = 99;
    pub const MEMORY_CATEGORY_GAMEFACE_CSS: i32 = 100;
    pub const MEMORY_CATEGORY_GAMEFACE_DISPLAY: i32 = 101;
    pub const MEMORY_CATEGORY_GAMEFACE_TEMP_ALLOCATOR: i32 = 102;
    pub const MEMORY_CATEGORY_GAMEFACE_POOL_ALLOCATOR: i32 = 103;
    pub const MEMORY_CATEGORY_GAMEFACE_DUMP: i32 = 104;
    pub const MEMORY_CATEGORY_GAMEFACE_MEDIA: i32 = 105;
    pub const MEMORY_CATEGORY_GAMEFACE_JSON: i32 = 106;
    pub const MEMORY_CATEGORY_GAMEFACE_SCRIPT_ENGINE: i32 = 107;
    pub const MEMORY_CATEGORY_GAMEFACE_SCRIPT: i32 = 108;
    pub const MEMORY_CATEGORY_GAMEFACE_LAYOUT: i32 = 109;
    pub const MEMORY_CATEGORY_EXECUTABLE: i32 = 110;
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
