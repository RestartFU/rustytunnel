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
impl Wire for TakeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.transfer_stack_request_action.marshal(io)?;
        Ok(())
    }
}
impl Wire for PlaceStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.transfer_stack_request_action.marshal(io)?;
        Ok(())
    }
}
impl Wire for ConsumeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.destroy_stack_request_action.marshal(io)?;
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
impl Wire for DataStoreChangeEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.change_type)?;
        match self.change_type {
            0 => {
                self.update.marshal(io)?;
            }
            1 => {
                self.change.marshal(io)?;
            }
            2 => {
                self.removal.marshal(io)?;
            }
            _ => bail!("invalid DataStoreChangeEntry variant"),
        }
        Ok(())
    }
}
impl Wire for DataStoreValue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.control_type)?;
        match self.control_type {
            0 => {
                io.f64(&mut self.double_value)?;
            }
            1 => {
                io.bool(&mut self.bool_value)?;
            }
            2 => {
                io.string(&mut self.string_value)?;
            }
            _ => bail!("invalid DataStoreValue variant"),
        }
        Ok(())
    }
}
impl Wire for ItemEnchantments {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.slot)?;
        for items in &mut self.enchantments {
            io.slice(items, Wire::marshal)?;
        }
        Ok(())
    }
}
impl Wire for UseItemTransactionData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        {
            let mut x = self.action_type as _;
            io.var_i32(&mut x)?;
            self.action_type = x as _;
        }
        {
            let mut x = self.trigger_type as _;
            io.u8(&mut x)?;
            self.trigger_type = x as _;
        }
        io.block_pos(&mut self.block_position)?;
        {
            let mut x = self.block_face as _;
            io.u8(&mut x)?;
            self.block_face = x as _;
        }
        io.var_i32(&mut self.hot_bar_slot)?;
        io.u8(&mut self.hand)?;
        self.held_item.marshal(io)?;
        io.vec3(&mut self.position)?;
        io.vec3(&mut self.clicked_position)?;
        io.var_u32(&mut self.block_runtime_id)?;
        io.u8(&mut self.client_prediction)?;
        io.u8(&mut self.client_cooldown_state)?;
        Ok(())
    }
}
impl Wire for ItemStackResponseData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.status)?;
        io.var_i32(&mut self.request_id)?;
        let mut has = !self.container_info.is_empty();
        io.bool(&mut has)?;
        if has {
            io.slice(&mut self.container_info, Wire::marshal)?;
        }
        Ok(())
    }
}
impl Wire for StackResponseSlotInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.slot)?;
        io.u8(&mut self.hotbar_slot)?;
        io.u8(&mut self.count)?;
        let mut id = (self.stack_network_id > 0).then_some(self.stack_network_id);
        io.optional(&mut id, |v, io| io.var_i32(v))?;
        self.stack_network_id = id.unwrap_or_default();
        io.string(&mut self.custom_name)?;
        io.optional(&mut self.filtered_custom_name, |v, io| io.string(v))?;
        io.var_i32(&mut self.durability_correction)?;
        ensure!(
            i16::try_from(self.durability_correction).is_ok(),
            "invalid StackResponseSlotInfo"
        );
        Ok(())
    }
}
impl Wire for CraftGrindstoneRecipeStackRequestAction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        {
            let mut x = self.recipe_network_id as _;
            io.i32(&mut x)?;
            self.recipe_network_id = x as _;
        }
        io.u8(&mut self.number_of_crafts)?;
        io.var_i32(&mut self.cost)?;
        Ok(())
    }
}
impl Wire for MapTrackedObject {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.i32(&mut self.kind)?;
        io.optional(&mut self.entity_unique_id, |v, io| io.var_i64(v))?;
        io.optional(&mut self.block_position, |v, io| io.block_pos(v))?;
        ensure!(self.kind == 0 || self.kind == 1, "invalid MapTrackedObject");
        Ok(())
    }
}
impl Wire for Animate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        io.var_u64(&mut self.entity_runtime_id)?;
        io.f32(&mut self.data)?;
        let mut present = self.swing_source != 0;
        io.bool(&mut present)?;
        if present {
            io.swing_sources(&mut self.swing_source)?;
        }
        io.u8(&mut self.hand)?;
        Ok(())
    }
}
impl Wire for AvailableCommands {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.enum_values, |v, io| io.string(v))?;
        io.slice(&mut self.chained_subcommand_values, |v, io| io.string(v))?;
        io.slice(&mut self.suffixes, |v, io| io.string(v))?;
        io.slice(&mut self.enums, Wire::marshal)?;
        io.slice(&mut self.chained_subcommands, Wire::marshal)?;
        io.slice(&mut self.commands, Wire::marshal)?;
        io.slice(&mut self.dynamic_enums, Wire::marshal)?;
        io.slice(&mut self.constraints, Wire::marshal)?;
        Ok(())
    }
}
impl Wire for BookEdit {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.inventory_slot)?;
        io.var_u32(&mut self.action_type)?;
        match self.action_type {
            0 | 1 => {
                io.var_i32(&mut self.page_number)?;
                io.string(&mut self.text)?;
                io.string(&mut self.photo_name)?;
            }
            2 => {
                io.var_i32(&mut self.page_number)?;
            }
            3 => {
                io.var_i32(&mut self.page_number)?;
                io.var_i32(&mut self.secondary_page_number)?;
            }
            4 => {
                io.string(&mut self.title)?;
                io.string(&mut self.author)?;
                io.string(&mut self.xuid)?;
            }
            _ => bail!("invalid BookEdit variant"),
        }
        Ok(())
    }
}
impl Wire for ClientBoundMapItemData {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.map_id)?;
        io.u8(&mut self.dimension)?;
        io.bool(&mut self.locked_map)?;
        io.block_pos(&mut self.origin)?;
        io.optional(&mut self.maps_included_in, |v, io| {
            io.slice(v, |x, io| io.var_i64(x))
        })?;
        io.optional(&mut self.scale, |v, io| io.u8(v))?;
        io.optional(&mut self.tracked_objects, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.optional(&mut self.decorations, |v, io| io.slice(v, Wire::marshal))?;
        io.optional(&mut self.width, |v, io| io.var_i32(v))?;
        io.optional(&mut self.height, |v, io| io.var_i32(v))?;
        io.optional(&mut self.x_offset, |v, io| io.var_i32(v))?;
        io.optional(&mut self.y_offset, |v, io| io.var_i32(v))?;
        io.optional(&mut self.pixels, |v, io| io.slice(v, |x, io| io.be_argb(x)))?;
        Ok(())
    }
}
impl Wire for ClientMovementPredictionSync {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.actor_flags.marshal(io)?;
        io.f32(&mut self.bounding_box_scale)?;
        io.f32(&mut self.bounding_box_width)?;
        io.f32(&mut self.bounding_box_height)?;
        io.f32(&mut self.movement_speed)?;
        io.f32(&mut self.underwater_movement_speed)?;
        io.f32(&mut self.lava_movement_speed)?;
        io.f32(&mut self.jump_strength)?;
        io.f32(&mut self.health)?;
        io.f32(&mut self.hunger)?;
        io.f32(&mut self.friction_modifier)?;
        io.f32(&mut self.bounciness)?;
        io.f32(&mut self.air_drag_modifier)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.bool(&mut self.flying)?;
        Ok(())
    }
}
impl Wire for ClientBoundAttributeLayerSync {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.payload_type)?;
        match self.payload_type {
            0 => {
                io.slice(&mut self.layers, Wire::marshal)?;
            }
            1 => {
                io.string(&mut self.layer_name)?;
                io.var_i32(&mut self.dimension_id)?;
                self.settings.marshal(io)?;
            }
            2 => {
                io.string(&mut self.layer_name)?;
                io.var_i32(&mut self.dimension_id)?;
                io.slice(&mut self.environment_attributes, Wire::marshal)?;
            }
            3 => {
                io.string(&mut self.layer_name)?;
                io.var_i32(&mut self.dimension_id)?;
                io.slice(&mut self.remove_attribute_names, |v, io| io.string(v))?;
            }
            _ => bail!("invalid ClientBoundAttributeLayerSync variant"),
        }
        Ok(())
    }
}
impl Wire for CommandBlockUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.block)?;
        if self.block {
            io.block_pos(&mut self.position)?;
            io.var_u32(&mut self.mode)?;
            io.bool(&mut self.needs_redstone)?;
            io.bool(&mut self.conditional)?;
        } else {
            io.var_u64(&mut self.minecart_entity_runtime_id)?;
        }
        io.string(&mut self.command)?;
        io.string(&mut self.last_output)?;
        io.string(&mut self.name)?;
        io.string(&mut self.filtered_name)?;
        io.bool(&mut self.should_track_output)?;
        io.u32(&mut self.tick_delay)?;
        io.bool(&mut self.execute_on_first_tick)?;
        io.bool(&mut self.last_output_is_raw_message)?;
        Ok(())
    }
}
impl Wire for Disconnect {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.reason)?;
        let mut hidden = u32::from(self.hide_disconnection_screen);
        io.var_u32(&mut hidden)?;
        self.hide_disconnection_screen = hidden != 0;
        if !self.hide_disconnection_screen {
            io.string(&mut self.message)?;
            io.string(&mut self.filtered_message)?;
        }
        Ok(())
    }
}
impl Wire for InventoryTransaction {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.legacy_request_id)?;
        let mut legacy = self.legacy_request_id < -1 && self.legacy_request_id & 1 == 0;
        io.bool(&mut legacy)?;
        if legacy {
            io.slice(&mut self.legacy_set_item_slots, Wire::marshal)?;
        }
        self.transaction_data.tag(io)?;
        io.slice(&mut self.actions, Wire::marshal)?;
        self.transaction_data.marshal(io)?;
        Ok(())
    }
}
impl Wire for LevelChunk {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.chunk_pos(&mut self.position)?;
        io.var_i32(&mut self.dimension)?;
        io.var_u32(&mut self.sub_chunk_count)?;
        ensure!(self.sub_chunk_count <= 64, "invalid LevelChunk");
        io.optional(&mut self.sub_chunk_limit, |v, io| io.var_i32(v))?;
        io.bool(&mut self.cache_enabled)?;
        io.slice(&mut self.blob_hashes, |v, io| io.u64(v))?;
        io.byte_slice(&mut self.raw_payload)?;
        io.bool(&mut self.client_biome_update)?;
        Ok(())
    }
}
impl Wire for MoveActorAbsolute {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.u8(&mut self.flags)?;
        io.vec3(&mut self.position)?;
        for angle in &mut self.rotation {
            io.angle(angle)?;
        }
        Ok(())
    }
}
impl Wire for NetworkChunkPublisherUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.position)?;
        io.var_u32(&mut self.radius)?;
        let mut n = self.saved_chunks.len().try_into()?;
        io.u32(&mut n)?;
        ensure!(n <= 9216, "too many saved chunks");
        let limit = io.slice_limit;
        io.slice_limit = 9216;
        let result = io.elements(&mut self.saved_chunks, n as usize, |v, io| io.chunk_pos(v));
        io.slice_limit = limit;
        result?;
        Ok(())
    }
}
impl Wire for PlayerAuthInput {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.pitch)?;
        io.f32(&mut self.yaw)?;
        io.vec3(&mut self.position)?;
        io.vec2(&mut self.move_vector)?;
        io.f32(&mut self.head_yaw)?;
        io.slice(&mut self.input_data, |v, io| io.var_i32(v))?;
        for (i, id) in self.input_data.iter().enumerate() {
            ensure!(
                (0..constants::INPUT_FLAG_COUNT).contains(id) && !self.input_data[..i].contains(id),
                "invalid or duplicate input flag"
            );
        }
        io.var_u32(&mut self.input_mode)?;
        io.var_u32(&mut self.play_mode)?;
        io.var_i32(&mut self.interaction_model)?;
        io.f32(&mut self.interact_pitch)?;
        io.f32(&mut self.interact_yaw)?;
        io.var_u64(&mut self.tick)?;
        io.vec3(&mut self.delta)?;
        io.optional(&mut self.item_interaction_data, |v, io| {
            io.player_inventory_action(v)
        })?;
        io.optional(&mut self.item_stack_request, Wire::marshal)?;
        io.optional(&mut self.block_actions, |v, io| io.slice(v, Wire::marshal))?;
        io.optional(&mut self.vehicle_rotation, |v, io| io.vec2(v))?;
        io.optional(&mut self.client_predicted_vehicle, |v, io| io.var_i64(v))?;
        io.vec2(&mut self.analogue_move_vector)?;
        io.vec3(&mut self.camera_orientation)?;
        io.vec2(&mut self.raw_move_vector)?;
        Ok(())
    }
}
impl Wire for PlayerLocation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        {
            let mut x = self.kind as _;
            io.var_u32(&mut x)?;
            self.kind = x as _;
        }
        io.var_i32(&mut self.kind)?;
        match self.kind {
            0 => {
                io.vec3(&mut self.position)?;
            }
            1 => {}
            _ => bail!("invalid PlayerLocation variant"),
        }
        Ok(())
    }
}
impl Wire for PlayerUpdateEntityOverrides {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.entity_unique_id)?;
        io.var_u32(&mut self.property_index)?;
        io.var_u32(&mut self.kind)?;
        io.variant(
            self.kind,
            &[
                "clearoverrides",
                "removeoverride",
                "setintoverride",
                "setfloatoverride",
            ],
        )?;
        match self.kind {
            2 => io.i32(&mut self.int_value)?,
            3 => io.f32(&mut self.float_value)?,
            _ => {}
        }
        Ok(())
    }
}
impl Wire for PlayerVideoCapture {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        for _ in 0..2 {
            io.var_u32(&mut self.action)?;
            if self.action == 0 {
                io.i32(&mut self.frame_rate)?;
                io.string(&mut self.file_prefix)?;
            }
        }
        Ok(())
    }
}
impl Wire for ResourcePackClientResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.response)?;
        io.variant(
            self.response,
            &[
                "cancel",
                "downloading",
                "downloadingfinished",
                "resourcepackstackfinished",
            ],
        )?;
        if self.response == 1 {
            io.slice(&mut self.packs_to_download, |v, io| io.string(v))?;
        }
        Ok(())
    }
}
impl Wire for ServerBoundDiagnostics {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.average_frames_per_second)?;
        io.f32(&mut self.average_server_sim_tick_time)?;
        io.f32(&mut self.average_client_sim_tick_time)?;
        io.f32(&mut self.average_begin_frame_time)?;
        io.f32(&mut self.average_input_time)?;
        io.f32(&mut self.average_render_time)?;
        io.f32(&mut self.average_end_frame_time)?;
        io.f32(&mut self.average_remainder_time_percent)?;
        io.f32(&mut self.average_unaccounted_time_percent)?;
        io.slice(&mut self.memory_category_values, Wire::marshal)?;
        io.slice(&mut self.entity_diagnostics, Wire::marshal)?;
        io.slice(&mut self.system_diagnostics, Wire::marshal)?;
        io.optional(&mut self.system_categories, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.slice(&mut self.whisker_scopes, Wire::marshal)?;
        Ok(())
    }
}
impl Wire for SetScoreboardIdentity {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_type)?;
        ensure!(self.action_type <= 1, "invalid SetScoreboardIdentity");
        io.slice(&mut self.entries, Wire::marshal)?;
        Ok(())
    }
}
impl Wire for StructureTemplateDataResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.structure_name)?;
        io.bool(&mut self.success)?;
        if self.success {
            io.nbt(&mut self.structure_template)?;
        }
        io.u8(&mut self.response_type)?;
        Ok(())
    }
}
impl Wire for SyncWorldClocks {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.payload_type)?;
        match self.payload_type {
            0 => {
                io.slice(&mut self.sync_states, Wire::marshal)?;
            }
            1 => {
                io.slice(&mut self.clocks, Wire::marshal)?;
            }
            2 => {
                io.var_u64(&mut self.add_clock_id)?;
                io.slice(&mut self.add_time_markers, Wire::marshal)?;
            }
            3 => {
                io.var_u64(&mut self.remove_clock_id)?;
                io.slice(&mut self.remove_time_marker_i_ds, |v, io| io.var_u64(v))?;
            }
            _ => bail!("invalid SyncWorldClocks variant"),
        }
        Ok(())
    }
}
impl Wire for Text {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.needs_translation)?;
        let mut category = match self.text_type {
            1 | 7 | 8 => 1,
            2..=4 => 2,
            _ => 0,
        };
        io.u8(&mut category)?;
        io.u8(&mut self.text_type)?;
        ensure!(self.text_type <= 11, "invalid text type");
        if matches!(self.text_type, 1 | 7 | 8) {
            io.string(&mut self.source_name)?;
            ensure!(self.source_name.len() <= 256, "source name too long");
        }
        io.string(&mut self.message)?;
        ensure!(
            (1..=65536).contains(&self.message.len()),
            "invalid message length"
        );
        if matches!(self.text_type, 2..=4) {
            io.slice(&mut self.parameters, |v, io| io.string(v))?;
            ensure!(self.parameters.len() <= 4, "too many parameters");
            io.bool(&mut self.queue)?;
        }
        io.string(&mut self.xuid)?;
        io.string(&mut self.platform_chat_id)?;
        io.optional(&mut self.filtered_message, |v, io| io.string(v))?;
        ensure!(
            self.xuid.len() <= 64
                && self.platform_chat_id.len() <= 256
                && self
                    .filtered_message
                    .as_ref()
                    .is_none_or(|m| m.len() <= 65536),
            "text field too long"
        );
        Ok(())
    }
}
impl Wire for PlayerListEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut variant = u32::from(self.action_type == 0);
        io.var_u32(&mut variant)?;
        io.u8(&mut self.action_type)?;
        ensure!(variant <= 1, "invalid player list action");
        self.action_type = 1 - variant as u8;
        io.uuid(&mut self.uuid)?;
        if variant == 0 {
            return Ok(());
        }
        io.var_i64(&mut self.entity_unique_id)?;
        io.string(&mut self.username)?;
        io.string(&mut self.xuid)?;
        io.string(&mut self.play_fab_id)?;
        io.string(&mut self.platform_chat_id)?;
        io.i32(&mut self.build_platform)?;
        self.skin.marshal(io)?;
        io.bool(&mut self.teacher)?;
        io.bool(&mut self.host)?;
        io.bool(&mut self.sub_client)?;
        io.be_argb(&mut self.player_colour)?;
        Ok(())
    }
}
impl Wire for RecipeUnlockRequirement {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.context)?;
        let mut present = self.context == 0;
        io.bool(&mut present)?;
        if present {
            io.slice(&mut self.ingredients, Wire::marshal)?;
        }
        Ok(())
    }
}
impl Wire for ShapelessRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        io.slice(&mut self.input, |v, io| v.marshal(io))?;
        io.slice(&mut self.output, |v, io| v.marshal(io))?;
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.block)?;
        io.var_i32(&mut self.priority)?;
        io.optional(&mut self.unlock_requirement, Wire::marshal)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
impl Wire for ShapedRecipe {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.recipe_id)?;
        io.var_i32(&mut self.width)?;
        io.var_i32(&mut self.height)?;
        io.slice(&mut self.input, |v, io| v.marshal(io))?;
        ensure!(
            self.input.len() as i64 == i64::from(self.width) * i64::from(self.height),
            "invalid ShapedRecipe"
        );
        io.slice(&mut self.output, |v, io| v.marshal(io))?;
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.block)?;
        io.var_i32(&mut self.priority)?;
        io.bool(&mut self.assume_symmetry)?;
        io.optional(&mut self.unlock_requirement, Wire::marshal)?;
        io.var_u32(&mut self.recipe_network_id)?;
        Ok(())
    }
}
impl Wire for ScoreboardEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut kind = self.identity_type as u32;
        io.var_u32(&mut kind)?;
        io.variant(
            kind,
            &["remove", "changeplayer", "changeentity", "changefakeplayer"],
        )?;
        self.identity_type = kind as u8;
        io.var_i64(&mut self.entry_id)?;
        if kind == 0 {
            let mut present = !self.objective_name.is_empty();
            io.bool(&mut present)?;
            if present {
                io.string(&mut self.objective_name)?;
            }
        } else {
            io.string(&mut self.objective_name)?;
            io.i32(&mut self.score)?;
            if kind == 3 {
                io.string(&mut self.display_name)?;
            } else {
                io.var_i64(&mut self.entity_unique_id)?;
            }
        }
        Ok(())
    }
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
impl Wire for SoundDataUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut index = self.kind as u32;
        io.var_u32(&mut index)?;
        io.u8(&mut self.kind)?;
        match self.kind {
            0 | 5 | 6 => {}
            1 => {
                io.f32(&mut self.volume)?;
            }
            2 => {
                io.f32(&mut self.pitch)?;
            }
            3 => {
                io.f32(&mut self.duration)?;
                io.f32(&mut self.target_volume)?;
            }
            4 => {
                io.f32(&mut self.seconds)?;
            }
            _ => bail!("invalid SoundDataUpdate variant"),
        }
        Ok(())
    }
}
impl Wire for StackRequestSlotInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.container.marshal(io)?;
        io.u8(&mut self.slot)?;
        io.i32(&mut self.stack_network_id)?;
        Ok(())
    }
}
impl Wire for PlayerMovementSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.rewind_history_size)?;
        io.bool(&mut self.server_authoritative_block_breaking)?;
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
