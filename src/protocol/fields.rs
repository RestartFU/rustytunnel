use super::*;

impl Io<'_> {
    pub(super) fn enum_name(&mut self, idx: usize, names: &[&str]) -> Result<usize> {
        let mut name = names.get(idx).copied().unwrap_or_default().to_owned();
        self.string(&mut name)?;
        names
            .iter()
            .position(|s| !s.is_empty() && *s == name)
            .context("unknown enum name")
    }
    pub(super) fn variant(&mut self, idx: u32, names: &[&str]) -> Result<()> {
        let mut name = names
            .get(idx as usize)
            .context("unknown variant")?
            .to_string();
        self.string(&mut name)
    }
    pub(super) fn attribute_bool_operations(&mut self, v: &mut i32) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &[
                "override",
                "alpha_blend",
                "and",
                "nand",
                "or",
                "nor",
                "xor",
                "xnor",
            ],
        )? as _;
        Ok(())
    }
    pub(super) fn attribute_float_operations(&mut self, v: &mut i32) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &[
                "override",
                "alpha_blend",
                "add",
                "subtract",
                "multiply",
                "minimum",
                "maximum",
            ],
        )? as _;
        Ok(())
    }
    pub(super) fn attribute_colour_operations(&mut self, v: &mut i32) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &["override", "alpha_blend", "add", "subtract", "multiply"],
        )? as _;
        Ok(())
    }
    pub(super) fn attribute_string_operations(&mut self, v: &mut i32) -> Result<()> {
        *v = self.enum_name(*v as usize, &["override"])? as _;
        Ok(())
    }
    pub(super) fn audio_content_playback_types(&mut self, v: &mut u8) -> Result<()> {
        *v = self.enum_name(*v as usize, &["music", "sound", "concurrentmusic"])? as _;
        Ok(())
    }
    pub(super) fn music_playback_states(&mut self, v: &mut u8) -> Result<()> {
        *v = self.enum_name(*v as usize, &["local", "online", "notfound", "pending"])? as _;
        Ok(())
    }
    pub(super) fn easing_types(&mut self, v: &mut i32) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &[
                "linear",
                "spring",
                "in_quad",
                "out_quad",
                "in_out_quad",
                "in_cubic",
                "out_cubic",
                "in_out_cubic",
                "in_quart",
                "out_quart",
                "in_out_quart",
                "in_quint",
                "out_quint",
                "in_out_quint",
                "in_sine",
                "out_sine",
                "in_out_sine",
                "in_expo",
                "out_expo",
                "in_out_expo",
                "in_circ",
                "out_circ",
                "in_out_circ",
                "in_bounce",
                "out_bounce",
                "in_out_bounce",
                "in_back",
                "out_back",
                "in_out_back",
                "in_elastic",
                "out_elastic",
                "in_out_elastic",
                "inverse_lerp",
            ],
        )? as _;
        Ok(())
    }
    pub(super) fn command_permission_levels(&mut self, v: &mut u8) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &["any", "gamedirectors", "admin", "host", "owner", "internal"],
        )? as _;
        Ok(())
    }
    pub(super) fn command_origins(&mut self, v: &mut u32) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &[
                "player",
                "commandblock",
                "minecartcommandblock",
                "devconsole",
                "test",
                "automationplayer",
                "clientautomation",
                "dedicatedserver",
                "entity",
                "virtual",
                "gameargument",
                "entityserver",
                "precompiled",
                "gamedirectorentityserver",
                "scripting",
                "executecontext",
            ],
        )? as _;
        Ok(())
    }
    pub(super) fn swing_sources(&mut self, v: &mut u8) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &[
                "",
                "none",
                "build",
                "mine",
                "interact",
                "attack",
                "useitem",
                "throwitem",
                "dropitem",
                "event",
            ],
        )? as _;
        Ok(())
    }
    pub(super) fn client_bound_debug_renderer_types(&mut self, v: &mut u32) -> Result<()> {
        *v = self.enum_name(*v as usize, &["cleardebugmarkers", "adddebugmarkercube"])? as _;
        Ok(())
    }
    pub(super) fn command_output_types(&mut self, v: &mut u8) -> Result<()> {
        *v = self.enum_name(
            *v as usize,
            &["none", "lastoutput", "silent", "alloutput", "dataset"],
        )? as _;
        Ok(())
    }

    pub(super) fn optional_easing_type(&mut self, x: &mut Option<i32>) -> Result<()> {
        self.optional(x, |v, io| io.easing_types(v))
    }
    pub(super) fn music_playback_state(&mut self, x: &mut u8) -> Result<()> {
        self.music_playback_states(x)
    }
    pub(super) fn audio_content_playback_type(&mut self, x: &mut u8) -> Result<()> {
        self.audio_content_playback_types(x)
    }
    pub(super) fn player_inventory_action(&mut self, x: &mut UseItemTransactionData) -> Result<()> {
        self.var_i32(&mut x.legacy_request_id)?;
        self.optional(&mut x.legacy_set_item_slots, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        self.slice(&mut x.actions, Wire::marshal)?;
        x.marshal(self)
    }
}

impl Io<'_> {
    pub(super) fn event_type(&mut self, v: &mut EventData) -> Result<()> {
        let mut k = v.kind() as i32;
        self.var_i32(&mut k)?;
        if self.reading() {
            *v = EventData::from_kind(k as u32)?;
        }
        Ok(())
    }
    pub(super) fn event_ordinal(&mut self, v: &mut EventData) -> Result<()> {
        let mut k = v.ordinal()?;
        self.var_u32(&mut k)
    }
    pub(super) fn ability_value(&mut self, v: &mut Value) -> Result<()> {
        let (mut k, mut b, mut f) = match v {
            Value::Bool(b) => (1, *b, 0.),
            Value::Float(f) => (2, false, *f),
            _ if self.reading() => (0, false, 0.),
            _ => bail!("invalid ability"),
        };
        self.u8(&mut k)?;
        self.bool(&mut b)?;
        self.f32(&mut f)?;
        *v = match k {
            1 => Value::Bool(b),
            2 => Value::Float(f),
            _ => bail!("invalid ability"),
        };
        Ok(())
    }
    pub(super) fn stack_request_item_descriptor_count(
        &mut self,
        x: &mut ItemDescriptorCount,
    ) -> Result<()> {
        let mut k = x.descriptor.kind();
        let mut legacy = k as u8;
        self.var_u32(&mut k)?;
        self.u8(&mut legacy)?;
        if self.reading() {
            x.descriptor = ItemDescriptor::from_kind(k)?;
        }
        x.descriptor.marshal(self)?;
        let mut count = x.count as u16;
        self.u16(&mut count)?;
        x.count = count.into();
        Ok(())
    }
}
