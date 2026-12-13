use crate::protocol::*;

pub mod constants {
    pub const ATTRIBUTE_LAYER_PAYLOAD_TYPE_UPDATE_LAYERS: i32 = 0;
    pub const ATTRIBUTE_LAYER_PAYLOAD_TYPE_UPDATE_SETTINGS: i32 = 1;
    pub const ATTRIBUTE_LAYER_PAYLOAD_TYPE_UPDATE_ENVIRONMENT: i32 = 2;
    pub const ATTRIBUTE_LAYER_PAYLOAD_TYPE_REMOVE_ENVIRONMENT: i32 = 3;
    pub const ATTRIBUTE_DATA_TYPE_BOOL: i32 = 0;
    pub const ATTRIBUTE_DATA_TYPE_FLOAT: i32 = 1;
    pub const ATTRIBUTE_DATA_TYPE_COLOUR: i32 = 2;
    pub const ATTRIBUTE_DATA_TYPE_STRING: i32 = 3;
    pub const ATTRIBUTE_BOOL_OPERATION_OVERRIDE: i32 = 0;
    pub const ATTRIBUTE_BOOL_OPERATION_ALPHA_BLEND: i32 = 1;
    pub const ATTRIBUTE_BOOL_OPERATION_AND: i32 = 2;
    pub const ATTRIBUTE_BOOL_OPERATION_NAND: i32 = 3;
    pub const ATTRIBUTE_BOOL_OPERATION_OR: i32 = 4;
    pub const ATTRIBUTE_BOOL_OPERATION_NOR: i32 = 5;
    pub const ATTRIBUTE_BOOL_OPERATION_XOR: i32 = 6;
    pub const ATTRIBUTE_BOOL_OPERATION_XNOR: i32 = 7;
    pub const ATTRIBUTE_FLOAT_OPERATION_OVERRIDE: i32 = 0;
    pub const ATTRIBUTE_FLOAT_OPERATION_ALPHA_BLEND: i32 = 1;
    pub const ATTRIBUTE_FLOAT_OPERATION_ADD: i32 = 2;
    pub const ATTRIBUTE_FLOAT_OPERATION_SUBTRACT: i32 = 3;
    pub const ATTRIBUTE_FLOAT_OPERATION_MULTIPLY: i32 = 4;
    pub const ATTRIBUTE_FLOAT_OPERATION_MINIMUM: i32 = 5;
    pub const ATTRIBUTE_FLOAT_OPERATION_MAXIMUM: i32 = 6;
    pub const ATTRIBUTE_COLOUR_OPERATION_OVERRIDE: i32 = 0;
    pub const ATTRIBUTE_COLOUR_OPERATION_ALPHA_BLEND: i32 = 1;
    pub const ATTRIBUTE_COLOUR_OPERATION_ADD: i32 = 2;
    pub const ATTRIBUTE_COLOUR_OPERATION_SUBTRACT: i32 = 3;
    pub const ATTRIBUTE_COLOUR_OPERATION_MULTIPLY: i32 = 4;
    pub const ATTRIBUTE_STRING_OPERATION_OVERRIDE: i32 = 0;
    pub const NOISE_ALIGNMENT_TYPE_MIN_LOCAL_TRANSITION_END: i32 = 0;
    pub const ENVIRONMENT_ATTRIBUTE_PAYLOAD_TYPE_CONSTANT: i32 = 0;
    pub const ENVIRONMENT_ATTRIBUTE_PAYLOAD_TYPE_TRANSITION: i32 = 1;
    pub const ENVIRONMENT_ATTRIBUTE_PAYLOAD_TYPE_NOISE_TRANSITION: i32 = 2;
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

impl Wire for AttributeData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.kind)?;
        match self.kind {
            0 => {
                io.bool(&mut self.bool_value)?;
                io.attribute_bool_operations(&mut self.bool_operation)?;
            }
            1 => {
                io.f32(&mut self.float_value)?;
                io.attribute_float_operations(&mut self.float_operation)?;
                io.optional(&mut self.float_constraint_min, |v, io| io.f32(v))?;
                io.optional(&mut self.float_constraint_max, |v, io| io.f32(v))?;
            }
            2 => {
                io.int32_rgba(&mut self.colour_value)?;
                io.attribute_colour_operations(&mut self.colour_operation)?;
            }
            3 => {
                io.string(&mut self.string_value)?;
                io.attribute_string_operations(&mut self.string_operation)?;
            }
            _ => bail!("invalid AttributeData variant"),
        }
        Ok(())
    }
}

impl Wire for EnvironmentAttributeData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.attribute_name)?;
        io.var_u32(&mut self.payload_type)?;
        match self.payload_type {
            0 => {
                self.attribute.marshal(io)?;
            }
            1 => {
                self.from_attribute.marshal(io)?;
                self.to_attribute.marshal(io)?;
                self.transition_settings.marshal(io)?;
            }
            2 => {
                self.from_attribute.marshal(io)?;
                self.to_attribute.marshal(io)?;
                self.noise_transition_settings.marshal(io)?;
            }
            _ => bail!("invalid EnvironmentAttributeData variant"),
        }
        Ok(())
    }
}
