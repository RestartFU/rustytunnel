use crate::protocol::*;

pub mod constants {
    pub const COMMAND_PERMISSION_LEVEL_ANY: i32 = 0;
    pub const COMMAND_PERMISSION_LEVEL_GAME_DIRECTORS: i32 = 1;
    pub const COMMAND_PERMISSION_LEVEL_ADMIN: i32 = 2;
    pub const COMMAND_PERMISSION_LEVEL_HOST: i32 = 3;
    pub const COMMAND_PERMISSION_LEVEL_OWNER: i32 = 4;
    pub const COMMAND_PERMISSION_LEVEL_INTERNAL: i32 = 5;
    pub const COMMAND_ARG_VALID: i32 = 1048576;
    pub const COMMAND_ARG_ENUM: i32 = 2097152;
    pub const COMMAND_ARG_SUFFIXED: i32 = 16777216;
    pub const COMMAND_ARG_SOFT_ENUM: i32 = 67108864;
    pub const COMMAND_ARG_TYPE_INT: i32 = 1;
    pub const COMMAND_ARG_TYPE_FLOAT: i32 = 3;
    pub const COMMAND_ARG_TYPE_R_VALUE: i32 = 4;
    pub const COMMAND_ARG_TYPE_WILDCARD_INT: i32 = 5;
    pub const COMMAND_ARG_TYPE_OPERATOR: i32 = 6;
    pub const COMMAND_ARG_TYPE_COMPARE_OPERATOR: i32 = 7;
    pub const COMMAND_ARG_TYPE_TARGET: i32 = 8;
    pub const COMMAND_ARG_TYPE_STANDALONE_TARGET: i32 = 9;
    pub const COMMAND_ARG_TYPE_WILDCARD_TARGET: i32 = 10;
    pub const COMMAND_ARG_TYPE_NON_ID_TARGET: i32 = 11;
    pub const COMMAND_ARG_TYPE_SCORE_ARG: i32 = 12;
    pub const COMMAND_ARG_TYPE_SCORE_ARGS: i32 = 13;
    pub const COMMAND_ARG_TYPE_SCORE_SELECT_PARAM: i32 = 14;
    pub const COMMAND_ARG_TYPE_SCORE_SELECTOR: i32 = 15;
    pub const COMMAND_ARG_TYPE_TAG_SELECTOR: i32 = 16;
    pub const COMMAND_ARG_TYPE_FILEPATH: i32 = 17;
    pub const COMMAND_ARG_TYPE_FILE_PATH_VAL: i32 = 18;
    pub const COMMAND_ARG_TYPE_FILE_PATH_CONT: i32 = 19;
    pub const COMMAND_ARG_TYPE_INT_RANGE_VAL: i32 = 20;
    pub const COMMAND_ARG_TYPE_INT_RANGE_POST_VAL: i32 = 21;
    pub const COMMAND_ARG_TYPE_INT_RANGE: i32 = 22;
    pub const COMMAND_ARG_TYPE_INTEGER_RANGE: i32 = 23;
    pub const COMMAND_ARG_TYPE_RATIONAL_RANGE_VAL: i32 = 24;
    pub const COMMAND_ARG_TYPE_RATIONAL_RANGE_POST_VAL: i32 = 25;
    pub const COMMAND_ARG_TYPE_RATIONAL_RANGE: i32 = 26;
    pub const COMMAND_ARG_TYPE_RATIONAL_RANGE_FULL: i32 = 27;
    pub const COMMAND_ARG_TYPE_SELECTION_ARGS: i32 = 28;
    pub const COMMAND_ARG_TYPE_ARGS: i32 = 29;
    pub const COMMAND_ARG_TYPE_ARG: i32 = 30;
    pub const COMMAND_ARG_TYPE_M_ARG: i32 = 31;
    pub const COMMAND_ARG_TYPE_M_VALUE: i32 = 32;
    pub const COMMAND_ARG_TYPE_NAME: i32 = 33;
    pub const COMMAND_ARG_TYPE_TYPE: i32 = 34;
    pub const COMMAND_ARG_TYPE_FAMILY: i32 = 35;
    pub const COMMAND_ARG_TYPE_PERMISSION: i32 = 36;
    pub const COMMAND_ARG_TYPE_PERMISSIONS: i32 = 37;
    pub const COMMAND_ARG_TYPE_PERMISSION_SELECTOR: i32 = 38;
    pub const COMMAND_ARG_TYPE_PERMISSION_ELEMENT: i32 = 39;
    pub const COMMAND_ARG_TYPE_PERMISSION_ELEMENTS: i32 = 40;
    pub const COMMAND_ARG_TYPE_TAG: i32 = 41;
    pub const COMMAND_ARG_TYPE_HAS_ITEM_ELEMENT: i32 = 42;
    pub const COMMAND_ARG_TYPE_HAS_ITEM_ELEMENTS: i32 = 43;
    pub const COMMAND_ARG_TYPE_HAS_ITEM: i32 = 44;
    pub const COMMAND_ARG_TYPE_HAS_ITEMS: i32 = 45;
    pub const COMMAND_ARG_TYPE_HAS_ITEM_SELECTOR: i32 = 46;
    pub const COMMAND_ARG_TYPE_EQUIPMENT_SLOTS: i32 = 47;
    pub const COMMAND_ARG_TYPE_PROPERTY_VALUE: i32 = 48;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_PARAM_VALUE: i32 = 49;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_PARAM_ENUM_VALUE: i32 = 50;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_ARG: i32 = 51;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_ARGS: i32 = 52;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_ELEMENT: i32 = 53;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_ELEMENTS: i32 = 54;
    pub const COMMAND_ARG_TYPE_HAS_PROPERTY_SELECTOR: i32 = 55;
    pub const COMMAND_ARG_TYPE_STRING: i32 = 56;
    pub const COMMAND_ARG_TYPE_ID_CONTINUATION: i32 = 57;
    pub const COMMAND_ARG_TYPE_COORD_X_INT: i32 = 58;
    pub const COMMAND_ARG_TYPE_COORD_Y_INT: i32 = 59;
    pub const COMMAND_ARG_TYPE_COORD_Z_INT: i32 = 60;
    pub const COMMAND_ARG_TYPE_COORD_X_FLOAT: i32 = 61;
    pub const COMMAND_ARG_TYPE_COORD_Y_FLOAT: i32 = 62;
    pub const COMMAND_ARG_TYPE_COORD_Z_FLOAT: i32 = 63;
    pub const COMMAND_ARG_TYPE_BLOCK_POSITION: i32 = 64;
    pub const COMMAND_ARG_TYPE_POSITION: i32 = 65;
    pub const COMMAND_ARG_TYPE_MESSAGE_XP: i32 = 66;
    pub const COMMAND_ARG_TYPE_MESSAGE: i32 = 67;
    pub const COMMAND_ARG_TYPE_MESSAGE_ROOT: i32 = 68;
    pub const COMMAND_ARG_TYPE_POST_SELECTOR: i32 = 69;
    pub const COMMAND_ARG_TYPE_RAW_TEXT: i32 = 70;
    pub const COMMAND_ARG_TYPE_TEXT_CONTINUATION: i32 = 71;
    pub const COMMAND_ARG_TYPE_JSON_VALUE: i32 = 72;
    pub const COMMAND_ARG_TYPE_JSON_FIELD: i32 = 73;
    pub const COMMAND_ARG_TYPE_JSON: i32 = 74;
    pub const COMMAND_ARG_TYPE_JSON_OBJECT_FIELDS: i32 = 75;
    pub const COMMAND_ARG_TYPE_JSON_OBJECT_CONT: i32 = 76;
    pub const COMMAND_ARG_TYPE_JSON_ARRAY: i32 = 77;
    pub const COMMAND_ARG_TYPE_JSON_ARRAY_VALUES: i32 = 78;
    pub const COMMAND_ARG_TYPE_JSON_ARRAY_CONT: i32 = 79;
    pub const COMMAND_ARG_TYPE_BLOCK_STATE: i32 = 80;
    pub const COMMAND_ARG_TYPE_BLOCK_STATE_KEY: i32 = 81;
    pub const COMMAND_ARG_TYPE_BLOCK_STATE_VALUE: i32 = 82;
    pub const COMMAND_ARG_TYPE_BLOCK_STATE_VALUES: i32 = 83;
    pub const COMMAND_ARG_TYPE_BLOCK_STATES: i32 = 84;
    pub const COMMAND_ARG_TYPE_BLOCK_STATES_CONT: i32 = 85;
    pub const COMMAND_ARG_TYPE_CLOCK_TIME_MARKER: i32 = 86;
    pub const COMMAND_ARG_TYPE_COMMAND: i32 = 87;
    pub const COMMAND_ARG_TYPE_SLASH_COMMAND: i32 = 88;
    pub const COMMAND_ARG_TYPE_CODE_BUILDER_ARG: i32 = 89;
    pub const COMMAND_ARG_TYPE_CODE_BUILDER_ARGS: i32 = 90;
    pub const COMMAND_ARG_TYPE_CODE_BUILDER_SELECT_PARAM: i32 = 91;
    pub const COMMAND_ARG_TYPE_CODE_BUILDER_SELECTOR: i32 = 92;
    pub const COMMAND_ARG_TYPE_CHAINED_COMMAND: i32 = 134217728;
    pub const PARAM_OPTION_COLLAPSE_ENUM: i32 = 1;
    pub const PARAM_OPTION_HAS_SEMANTIC_CONSTRAINT: i32 = 2;
    pub const PARAM_OPTION_AS_CHAINED_COMMAND: i32 = 4;
    pub const COMMAND_ENUM_CONSTRAINT_CHEATS_ENABLED: i32 = 0;
    pub const COMMAND_ENUM_CONSTRAINT_OPERATOR_PERMISSIONS: i32 = 1;
    pub const COMMAND_ENUM_CONSTRAINT_HOST_PERMISSIONS: i32 = 2;
    pub const COMMAND_ORIGIN_PLAYER: i32 = 0;
    pub const COMMAND_ORIGIN_BLOCK: i32 = 1;
    pub const COMMAND_ORIGIN_MINECART_BLOCK: i32 = 2;
    pub const COMMAND_ORIGIN_DEV_CONSOLE: i32 = 3;
    pub const COMMAND_ORIGIN_TEST: i32 = 4;
    pub const COMMAND_ORIGIN_AUTOMATION_PLAYER: i32 = 5;
    pub const COMMAND_ORIGIN_CLIENT_AUTOMATION: i32 = 6;
    pub const COMMAND_ORIGIN_DEDICATED_SERVER: i32 = 7;
    pub const COMMAND_ORIGIN_ENTITY: i32 = 8;
    pub const COMMAND_ORIGIN_VIRTUAL: i32 = 9;
    pub const COMMAND_ORIGIN_GAME_ARGUMENT: i32 = 10;
    pub const COMMAND_ORIGIN_ENTITY_SERVER: i32 = 11;
    pub const COMMAND_ORIGIN_PRECOMPILED: i32 = 12;
    pub const COMMAND_ORIGIN_GAME_DIRECTOR_ENTITY_SERVER: i32 = 13;
    pub const COMMAND_ORIGIN_SCRIPT: i32 = 14;
    pub const COMMAND_ORIGIN_EXECUTOR: i32 = 15;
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

impl Wire for CommandOrigin {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.command_origins(&mut self.origin)?;
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.request_id)?;
        io.i64(&mut self.player_unique_id)?;
        Ok(())
    }
}

impl Wire for CommandEnum {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.kind)?;
        io.slice(&mut self.value_indices, |v, io| io.u32(v))?;
        Ok(())
    }
}
