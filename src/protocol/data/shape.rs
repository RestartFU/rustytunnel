use crate::protocol::*;

pub mod constants {
    pub const SHAPE_DATA_LAST: i32 = 0;
    pub const SHAPE_DATA_ARROW: i32 = 1;
    pub const SHAPE_DATA_TEXT: i32 = 2;
    pub const SHAPE_DATA_BOX: i32 = 3;
    pub const SHAPE_DATA_LINE: i32 = 4;
    pub const SHAPE_DATA_SPHERE: i32 = 5;
    pub const SHAPE_DATA_CYLINDER: i32 = 6;
    pub const SHAPE_DATA_PYRAMID: i32 = 7;
    pub const SHAPE_DATA_ELLIPSOID: i32 = 8;
    pub const SHAPE_DATA_CONE: i32 = 9;
    pub const PRIMITIVE_SHAPE_LINE: i32 = 0;
    pub const PRIMITIVE_SHAPE_BOX: i32 = 1;
    pub const PRIMITIVE_SHAPE_SPHERE: i32 = 2;
    pub const PRIMITIVE_SHAPE_CIRCLE: i32 = 3;
    pub const PRIMITIVE_SHAPE_TEXT: i32 = 4;
    pub const PRIMITIVE_SHAPE_ARROW: i32 = 5;
    pub const PRIMITIVE_SHAPE_CYLINDER: i32 = 6;
    pub const PRIMITIVE_SHAPE_PYRAMID: i32 = 7;
    pub const PRIMITIVE_SHAPE_ELLIPSOID: i32 = 8;
    pub const PRIMITIVE_SHAPE_CONE: i32 = 9;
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

#[derive(Clone, Debug, PartialEq)]
pub enum ShapeData {
    LastShape(Box<LastShape>),
    ArrowShape(Box<ArrowShape>),
    TextShape(Box<TextShape>),
    BoxShape(Box<BoxShape>),
    LineShape(Box<LineShape>),
    SphereShape(Box<SphereShape>),
    CylinderShape(Box<CylinderShape>),
    PyramidShape(Box<PyramidShape>),
    EllipsoidShape(Box<EllipsoidShape>),
    ConeShape(Box<ConeShape>),
}
impl Default for ShapeData {
    fn default() -> Self {
        Self::LastShape(Box::default())
    }
}
impl ShapeData {
    pub fn kind(&self) -> u32 {
        match self {
            Self::LastShape(..) => 0,
            Self::ArrowShape(..) => 1,
            Self::TextShape(..) => 2,
            Self::BoxShape(..) => 3,
            Self::LineShape(..) => 4,
            Self::SphereShape(..) => 5,
            Self::CylinderShape(..) => 6,
            Self::PyramidShape(..) => 7,
            Self::EllipsoidShape(..) => 8,
            Self::ConeShape(..) => 9,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::LastShape(Box::default()),
            1 => Self::ArrowShape(Box::default()),
            2 => Self::TextShape(Box::default()),
            3 => Self::BoxShape(Box::default()),
            4 => Self::LineShape(Box::default()),
            5 => Self::SphereShape(Box::default()),
            6 => Self::CylinderShape(Box::default()),
            7 => Self::PyramidShape(Box::default()),
            8 => Self::EllipsoidShape(Box::default()),
            9 => Self::ConeShape(Box::default()),
            _ => bail!("unknown ShapeData {kind}"),
        })
    }
}

impl Wire for ShapeData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = self.kind();
        io.var_u32(&mut k)?;
        if io.reading() {
            *self = Self::from_kind(k)?;
        }
        match self {
            Self::LastShape(x) => x.marshal(io),
            Self::ArrowShape(x) => x.marshal(io),
            Self::TextShape(x) => x.marshal(io),
            Self::BoxShape(x) => x.marshal(io),
            Self::LineShape(x) => x.marshal(io),
            Self::SphereShape(x) => x.marshal(io),
            Self::CylinderShape(x) => x.marshal(io),
            Self::PyramidShape(x) => x.marshal(io),
            Self::EllipsoidShape(x) => x.marshal(io),
            Self::ConeShape(x) => x.marshal(io),
        }
    }
}
