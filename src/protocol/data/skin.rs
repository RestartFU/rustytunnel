use crate::protocol::*;

pub mod constants {
    pub const ARM_SIZE_SLIM: i32 = 0;
    pub const ARM_SIZE_WIDE: i32 = 1;
    pub const SKIN_ANIMATION_HEAD: i32 = 1;
    pub const SKIN_ANIMATION_BODY32X32: i32 = 2;
    pub const SKIN_ANIMATION_BODY128X128: i32 = 3;
    pub const EXPRESSION_TYPE_LINEAR: i32 = 0;
    pub const EXPRESSION_TYPE_BLINKING: i32 = 1;
    pub const PIECE_TYPE_UNKNOWN: i32 = 0;
    pub const PIECE_TYPE_SKELETON: i32 = 1;
    pub const PIECE_TYPE_BODY: i32 = 2;
    pub const PIECE_TYPE_SKIN: i32 = 3;
    pub const PIECE_TYPE_BOTTOM: i32 = 4;
    pub const PIECE_TYPE_FEET: i32 = 5;
    pub const PIECE_TYPE_DRESS: i32 = 6;
    pub const PIECE_TYPE_TOP: i32 = 7;
    pub const PIECE_TYPE_HIGH_PANTS: i32 = 8;
    pub const PIECE_TYPE_HANDS: i32 = 9;
    pub const PIECE_TYPE_OUTERWEAR: i32 = 10;
    pub const PIECE_TYPE_FACIAL_HAIR: i32 = 11;
    pub const PIECE_TYPE_MOUTH: i32 = 12;
    pub const PIECE_TYPE_EYES: i32 = 13;
    pub const PIECE_TYPE_HAIR: i32 = 14;
    pub const PIECE_TYPE_HOOD: i32 = 15;
    pub const PIECE_TYPE_BACK: i32 = 16;
    pub const PIECE_TYPE_FACE_ACCESSORY: i32 = 17;
    pub const PIECE_TYPE_HEAD: i32 = 18;
    pub const PIECE_TYPE_LEGS: i32 = 19;
    pub const PIECE_TYPE_LEFT_LEG: i32 = 20;
    pub const PIECE_TYPE_RIGHT_LEG: i32 = 21;
    pub const PIECE_TYPE_ARMS: i32 = 22;
    pub const PIECE_TYPE_LEFT_ARM: i32 = 23;
    pub const PIECE_TYPE_RIGHT_ARM: i32 = 24;
    pub const PIECE_TYPE_CAPES: i32 = 25;
    pub const PIECE_TYPE_CLASSIC_SKIN: i32 = 26;
    pub const PIECE_TYPE_EMOTE: i32 = 27;
    pub const PIECE_TYPE_UNSUPPORTED: i32 = 28;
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

impl Wire for Skin {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.skin_id)?;
        io.byte_slice(&mut self.skin_resource_patch)?;
        io.u32(&mut self.skin_image_width)?;
        io.u32(&mut self.skin_image_height)?;
        io.byte_slice(&mut self.skin_data)?;
        io.slice(&mut self.animations, Wire::marshal)?;
        io.u32(&mut self.cape_image_width)?;
        io.u32(&mut self.cape_image_height)?;
        io.byte_slice(&mut self.cape_data)?;
        io.byte_slice(&mut self.skin_geometry)?;
        io.byte_slice(&mut self.geometry_data_engine_version)?;
        io.byte_slice(&mut self.animation_data)?;
        io.string(&mut self.cape_id)?;
        io.string(&mut self.full_id)?;
        io.u8(&mut self.arm_size)?;
        io.be_argb(&mut self.skin_colour)?;
        io.slice(&mut self.persona_pieces, Wire::marshal)?;
        io.slice(&mut self.piece_tint_colours, Wire::marshal)?;
        for (w, h, len) in [
            (
                self.skin_image_width,
                self.skin_image_height,
                self.skin_data.len(),
            ),
            (
                self.cape_image_width,
                self.cape_image_height,
                self.cape_data.len(),
            ),
        ]
        .into_iter()
        .chain(
            self.animations
                .iter()
                .map(|a| (a.image_width, a.image_height, a.image_data.len())),
        ) {
            ensure!(
                u64::from(w) * u64::from(h) == (len / 4) as u64 && len.is_multiple_of(4),
                "invalid image dimensions"
            );
        }
        io.bool(&mut self.premium_skin)?;
        io.bool(&mut self.persona_skin)?;
        io.bool(&mut self.persona_cape_on_classic_skin)?;
        io.bool(&mut self.primary_user)?;
        io.bool(&mut self.override_appearance)?;
        let mut flag = match self.trusted {
            None => "Unset",
            Some(true) => "True",
            Some(false) => "False",
        }
        .to_owned();
        io.string(&mut flag)?;
        self.trusted = match flag.to_ascii_lowercase().as_str() {
            "true" => Some(true),
            "false" => Some(false),
            "unset" => None,
            _ => bail!("unknown trust flag"),
        };
        io.string(&mut self.profile_hash)?;
        Ok(())
    }
}

impl Wire for PersonaPieceTintColour {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let pairs = [
            ("hand", "hands"),
            ("facial_hair", "facialhair"),
            ("face_accessory", "faceaccessory"),
            ("left_leg", "leftleg"),
            ("right_leg", "rightleg"),
            ("left_arm", "leftarm"),
            ("right_arm", "rightarm"),
            ("classic_skin", "classicskin"),
        ];
        let key = self.piece_type.trim_start_matches("persona_");
        let mut name = pairs
            .iter()
            .find(|p| p.0 == key)
            .map_or(key, |p| p.1)
            .to_owned();
        io.string(&mut name)?;
        if io.reading() && !name.is_empty() {
            self.piece_type = format!(
                "persona_{}",
                pairs
                    .iter()
                    .find(|p| p.1 == name)
                    .map_or(name.as_str(), |p| p.0)
            );
        }
        for colour in &mut self.colours {
            io.be_argb(colour)?;
        }
        Ok(())
    }
}
