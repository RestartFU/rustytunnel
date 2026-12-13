use super::*;
macro_rules! register {
    ($($name:ident, $client:literal, $server:literal;)+) => {
        pub use super::packet::{$($name,)+};

        pub const PACKETS: &[PacketInfo] = &[$(PacketInfo {
            id: $name::ID,
            name: stringify!($name),
            from_client: $client,
            from_server: $server,
        },)+];

        #[derive(Debug, Clone, PartialEq)]
        pub enum AnyPacket {
            $($name(Box<$name>),)+
            Unknown(u32, Vec<u8>),
        }

        impl AnyPacket {
            pub fn decode(id: u32, payload: &[u8]) -> Result<Self> {
                Self::decode_with_shield(id, payload, 0)
            }

            pub fn decode_with_shield(id: u32, payload: &[u8], shield: i32) -> Result<Self> {
                Self::decode_with_limit(id, payload, shield, 1024)
            }

            pub fn decode_with_limit(id: u32, payload: &[u8], shield: i32, limit: usize) -> Result<Self> {
                let mut io = Io::reader(payload);
                io.shield_id = shield;
                io.slice_limit = limit;
                let packet = match id {
                    $($name::ID => {
                        let mut value = Box::<$name>::default();
                        value.marshal(&mut io).context(stringify!($name))?;
                        Self::$name(value)
                    },)+
                    _ => return Ok(Self::Unknown(id, payload.to_vec())),
                };
                ensure!(io.remaining() == 0, "packet {id} has {} trailing bytes", io.remaining());
                Ok(packet)
            }

            pub fn to_packet(&self) -> Result<RawPacket> {
                self.to_packet_with_shield(0)
            }

            pub fn to_packet_with_shield(&self, shield: i32) -> Result<RawPacket> {
                let mut io = Io::writer();
                io.shield_id = shield;
                let id = match self {
                    $(Self::$name(packet) => {
                        packet.clone().marshal(&mut io)?;
                        $name::ID
                    },)+
                    Self::Unknown(id, data) => {
                        io.write(data);
                        *id
                    }
                };
                Ok(RawPacket {
                    header: Header { id, ..Default::default() },
                    payload: io.finish(),
                })
            }
        }
    };
}

register! {
    Login, true, true;
    PlayStatus, false, true;
    ServerToClientHandshake, false, true;
    ClientToServerHandshake, true, true;
    Disconnect, false, true;
    ResourcePacksInfo, false, true;
    ResourcePackStack, false, true;
    ResourcePackClientResponse, true, true;
    Text, true, true;
    SetTime, false, true;
    StartGame, false, true;
    AddPlayer, false, true;
    AddActor, false, true;
    RemoveActor, false, true;
    AddItemActor, false, true;
    ServerPlayerPostMovePosition, false, true;
    TakeItemActor, false, true;
    MoveActorAbsolute, false, true;
    MovePlayer, true, true;
    UpdateBlock, true, true;
    AddPainting, false, true;
    LevelEvent, false, true;
    BlockEvent, false, true;
    ActorEvent, true, true;
    MobEffect, false, true;
    UpdateAttributes, false, true;
    InventoryTransaction, true, true;
    MobEquipment, true, true;
    MobArmourEquipment, false, true;
    Interact, true, true;
    BlockPickRequest, true, true;
    ActorPickRequest, true, true;
    PlayerAction, true, true;
    HurtArmour, false, true;
    SetActorData, false, true;
    SetActorMotion, false, true;
    SetActorLink, true, true;
    SetHealth, false, true;
    SetSpawnPosition, false, true;
    Animate, true, true;
    Respawn, true, true;
    ContainerOpen, true, true;
    ContainerClose, true, true;
    PlayerHotBar, false, true;
    InventoryContent, false, true;
    InventorySlot, false, true;
    ContainerSetData, false, true;
    CraftingData, false, true;
    GUIDataPickItem, false, true;
    AdventureSettings, true, true;
    BlockActorData, true, true;
    LevelChunk, false, true;
    SetCommandsEnabled, false, true;
    SetDifficulty, false, true;
    ChangeDimension, false, true;
    SetPlayerGameType, true, true;
    PlayerList, false, true;
    SimpleEvent, true, true;
    Event, false, true;
    SpawnExperienceOrb, false, true;
    ClientBoundMapItemData, false, true;
    MapInfoRequest, true, true;
    RequestChunkRadius, true, true;
    ChunkRadiusUpdated, false, true;
    GameRulesChanged, false, true;
    Camera, false, true;
    BossEvent, true, true;
    ShowCredits, true, true;
    AvailableCommands, false, true;
    CommandRequest, true, true;
    CommandBlockUpdate, true, true;
    CommandOutput, false, true;
    UpdateTrade, false, true;
    UpdateEquip, false, true;
    ResourcePackDataInfo, false, true;
    ResourcePackChunkData, false, true;
    ResourcePackChunkRequest, true, true;
    Transfer, false, true;
    PlaySound, false, true;
    StopSound, false, true;
    SetTitle, false, true;
    AddBehaviourTree, false, true;
    StructureBlockUpdate, true, true;
    ShowStoreOffer, false, true;
    PurchaseReceipt, true, true;
    PlayerSkin, true, true;
    SubClientLogin, true, true;
    AutomationClientConnect, true, true;
    SetLastHurtBy, false, true;
    BookEdit, true, true;
    NPCRequest, true, true;
    PhotoTransfer, false, true;
    ModalFormRequest, false, true;
    ModalFormResponse, true, true;
    ServerSettingsRequest, true, true;
    ServerSettingsResponse, false, true;
    ShowProfile, false, true;
    SetDefaultGameType, true, true;
    RemoveObjective, false, true;
    SetDisplayObjective, false, true;
    SetScore, false, true;
    LabTable, true, true;
    UpdateBlockSynced, false, true;
    MoveActorDelta, false, true;
    SetScoreboardIdentity, false, true;
    SetLocalPlayerAsInitialised, true, true;
    UpdateSoftEnum, false, true;
    NetworkStackLatency, true, true;
    ScriptCustomEvent, true, true;
    SpawnParticleEffect, false, true;
    AvailableActorIdentifiers, false, true;
    NetworkChunkPublisherUpdate, false, true;
    BiomeDefinitionList, false, true;
    LevelSoundEvent, true, true;
    LevelEventGeneric, false, true;
    LecternUpdate, true, true;
    ClientCacheStatus, true, true;
    OnScreenTextureAnimation, false, true;
    MapCreateLockedCopy, true, true;
    StructureTemplateDataRequest, true, true;
    StructureTemplateDataResponse, true, true;
    ClientCacheBlobStatus, true, true;
    ClientCacheMissResponse, false, true;
    EducationSettings, false, true;
    Emote, true, true;
    MultiPlayerSettings, true, true;
    SettingsCommand, true, true;
    AnvilDamage, true, true;
    CompletedUsingItem, false, true;
    NetworkSettings, false, true;
    PlayerAuthInput, true, true;
    CreativeContent, false, true;
    PlayerEnchantOptions, false, true;
    ItemStackRequest, true, true;
    ItemStackResponse, false, true;
    PlayerArmourDamage, false, true;
    CodeBuilder, false, true;
    UpdatePlayerGameType, true, true;
    EmoteList, true, true;
    PositionTrackingDBServerBroadcast, false, true;
    PositionTrackingDBClientRequest, true, true;
    DebugInfo, true, true;
    PacketViolationWarning, true, true;
    MotionPredictionHints, false, true;
    AnimateEntity, false, true;
    CameraShake, false, true;
    PlayerFog, false, true;
    CorrectPlayerMovePrediction, false, true;
    ItemRegistry, false, true;
    FilterText, true, true;
    ClientBoundDebugRenderer, false, true;
    SyncActorProperty, false, true;
    SimulationType, false, true;
    NPCDialogue, false, true;
    EducationResourceURI, false, true;
    CreatePhoto, true, true;
    UpdateSubChunkBlocks, false, true;
    PhotoInfoRequest, true, true;
    SubChunk, false, true;
    SubChunkRequest, true, true;
    ClientStartItemCooldown, false, true;
    ScriptMessage, true, true;
    CodeBuilderSource, true, true;
    TickingAreasLoadStatus, false, true;
    DimensionData, false, true;
    AgentAction, false, true;
    ChangeMobProperty, false, true;
    LessonProgress, false, true;
    RequestAbility, true, true;
    RequestPermissions, true, true;
    ToastRequest, false, true;
    UpdateAbilities, false, true;
    UpdateAdventureSettings, false, true;
    DeathInfo, false, true;
    EditorNetwork, true, true;
    FeatureRegistry, false, true;
    ServerStats, false, true;
    RequestNetworkSettings, true, true;
    GameTestRequest, false, true;
    GameTestResults, true, true;
    UpdateClientInputLocks, false, true;
    ClientCheatAbility, false, true;
    CameraPresets, false, true;
    UnlockedRecipes, false, true;
    CameraInstruction, false, true;
    TrimData, false, true;
    OpenSign, true, true;
    AgentAnimation, false, true;
    RefreshEntitlements, false, true;
    PlayerToggleCrafterSlotRequest, true, true;
    SetPlayerInventoryOptions, true, true;
    SetHud, false, true;
    AwardAchievement, false, true;
    ClientBoundCloseForm, false, true;
    ServerBoundLoadingScreen, true, true;
    JigsawStructureData, false, true;
    CurrentStructureFeature, false, true;
    ServerBoundDiagnostics, true, true;
    CameraAimAssist, false, true;
    ContainerRegistryCleanup, false, true;
    MovementEffect, false, true;
    CameraAimAssistPresets, false, true;
    ClientCameraAimAssist, true, true;
    ClientMovementPredictionSync, true, true;
    UpdateClientOptions, true, true;
    PlayerVideoCapture, false, true;
    PlayerUpdateEntityOverrides, false, true;
    PlayerLocation, false, true;
    ClientBoundControlSchemeSet, false, true;
    PrimitiveShapes, false, true;
    ServerBoundPackSettingChange, true, true;
    ClientBoundDataStore, false, true;
    GraphicsOverrideParameter, false, true;
    ServerBoundDataStore, true, false;
    ClientBoundDataDrivenUIShowScreen, false, true;
    ClientBoundDataDrivenUICloseScreen, false, true;
    ClientBoundDataDrivenUIReload, false, true;
    ClientBoundTextureShift, false, true;
    VoxelShapes, false, true;
    CameraSpline, false, true;
    CameraAimAssistActorPriority, false, true;
    ResourcePacksReadyForValidation, true, false;
    LocatorBar, false, true;
    PartyChanged, true, false;
    ServerBoundDataDrivenScreenClosed, true, false;
    SyncWorldClocks, false, true;
    ClientBoundAttributeLayerSync, false, true;
    ServerStoreInfo, false, true;
    ServerPresenceInfo, false, true;
    ClientboundUpdateSoundData, false, true;
    SendPartyDestinationCookie, false, true;
    PartyDestinationCookieResponse, true, false;
    SetPlayerFurnaceOptions, true, true;
    RecordStarted, false, true;
    ClientboundMatchmakingState, false, true;
    ServerboundStonecutterSetRecipe, true, false;
    ClientboundStonecutterSetRecipe, false, true;
    ServerboundMatchmakingCancel, true, false;
    SetPassengerOfBlock, false, true;
    ServerboundCursorItemDrag, true, false;
    ClientboundPlayAudioContent, false, true;
    ServerboundRegisterAudioContent, true, false;
    Chat, true, true;
    ServerboundRequestOnlineMusicPlayback, true, false;
    ClientboundOnlineMusicPlaybackResponse, false, true;
    PlayerToggleArmorVisibilityRequest, true, false;
    ClientboundMusicPlaybackFailure, false, true;
    VirtualContainerOpen, false, true;
    VirtualContainerClose, true, true;
}
