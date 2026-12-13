package main

import (
	"bytes"
	"encoding/hex"
	"fmt"
	"github.com/go-gl/mathgl/mgl32"
	"github.com/sandertv/gophertunnel/minecraft/protocol"
	"github.com/sandertv/gophertunnel/minecraft/protocol/packet"
	"os"
	"reflect"
)

func populate(v reflect.Value, seed int) {
	if !v.CanSet() {
		return
	}
	switch v.Kind() {
	case reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			populate(v.Field(i), seed)
		}
	case reflect.Array:
		for i := 0; i < v.Len(); i++ {
			populate(v.Index(i), seed)
		}
	case reflect.Slice:
		if seed > 1 {
			v.Set(reflect.MakeSlice(v.Type(), 1, 1))
			populate(v.Index(0), 1)
		}
	case reflect.Bool:
		v.SetBool(true)
	case reflect.String:
		v.SetString("rust🐡")
	case reflect.Uint, reflect.Uint64, reflect.Uint32, reflect.Uint16, reflect.Uint8:
		v.SetUint(1)
	case reflect.Int, reflect.Int64, reflect.Int32, reflect.Int16, reflect.Int8:
		v.SetInt(1)
	case reflect.Float32, reflect.Float64:
		v.SetFloat(1.5)
	}
}
func encode(pk packet.Packet, seed int) (data []byte) {
	defer func() {
		if err := recover(); err != nil {
			if seed < 0 {
				panic(err)
			}
			data = nil
		}
	}()
	if seed > 0 {
		populate(reflect.ValueOf(pk).Elem(), seed)
	}
	if seed >= 0 {
		switch v := pk.(type) {
		case *packet.Text:
			v.Message = "hello"
		case *packet.Event:
			v.Event = &protocol.AchievementAwardedEvent{}
		case *packet.InventoryTransaction:
			v.TransactionData = &protocol.NormalTransactionData{}
		case *packet.ClientMovementPredictionSync:
			v.ActorFlags = protocol.NewBitset(protocol.EntityDataFlagCount)
		case *packet.PlayerAuthInput:
			v.InputData = protocol.NewInputFlagsFromIDs(packet.InputFlagCount, []int32{0, 7, 62})
		case *packet.ServerBoundPackSettingChange:
			v.PackSetting.Value = "test"
		case *packet.RequestAbility:
			v.Value = true
		}
	}
	buf := new(bytes.Buffer)
	if err := (&packet.Header{PacketID: pk.ID()}).Write(buf); err != nil {
		panic(err)
	}
	pk.Marshal(protocol.NewWriter(buf, 0))
	return buf.Bytes()
}

func variants() []packet.Packet {
	extra := []packet.Packet{
		&packet.InventorySlot{NewItem: protocol.ItemInstance{StackNetworkID: 3, Stack: protocol.ItemStack{ItemType: protocol.ItemType{NetworkID: 22, MetadataValue: 3}, BlockRuntimeID: -1, Count: 5, NBTData: map[string]any{"damage": int16(4)}, CanBePlacedOn: []string{"stone"}}}},
		&packet.GameRulesChanged{GameRules: []protocol.GameRule{{Name: "float", Value: float32(0.75)}, {Name: "unsigned", Value: uint32(256)}, {Name: "bool", Value: true}}},
		&packet.SetActorData{EntityRuntimeID: 42, EntityMetadata: protocol.EntityMetadata{0: byte(1), 1: int16(-1), 2: int32(32768), 3: float32(0.25), 4: "hello", 5: map[string]any{"x": int32(-4)}, 6: protocol.BlockPos{-1, 2, -3}, 7: int64(-400), 8: mgl32.Vec3{1, 2, 3}}},
		&packet.PlayerAuthInput{InputData: protocol.NewInputFlagsFromIDs(packet.InputFlagCount, []int32{4, 6, 32, 65}), ItemInteractionData: protocol.Option(protocol.UseItemTransactionData{LegacyRequestID: -2, BlockFace: 1}), BlockActions: protocol.Option([]protocol.PlayerBlockAction{{}})},
		&packet.ServerBoundPackSettingChange{PackSetting: protocol.PackSetting{Name: "quality", Value: []string{"low", "high"}}},
		&packet.LevelChunk{Position: protocol.ChunkPos{100, -20}, SubChunkLimit: protocol.Option(int32(-1)), BlobHashes: []uint64{0, 1, 1 << 63}, RawPayload: []byte{0, 255, 1}},
	}
	for i := byte(0); i <= 11; i++ {
		extra = append(extra, &packet.Text{TextType: i, Message: "Hello 🌍", SourceName: "Steve", FilteredMessage: protocol.Option("hello"), Parameters: []string{"one", "two"}})
	}
	for _, v := range []protocol.Event{&protocol.AchievementAwardedEvent{}, &protocol.EntityInteractEvent{}, &protocol.PortalBuiltEvent{}, &protocol.PortalUsedEvent{}, &protocol.MobKilledEvent{}, &protocol.CauldronUsedEvent{}, &protocol.PlayerDiedEvent{}, &protocol.BossKilledEvent{}, &protocol.SlashCommandExecutedEvent{}, &protocol.MobBornEvent{}, &protocol.CauldronInteractEvent{}, &protocol.ComposterInteractEvent{}, &protocol.BellUsedEvent{}, &protocol.EntityDefinitionTriggerEvent{}, &protocol.RaidUpdateEvent{}, &protocol.TargetBlockHitEvent{}, &protocol.PiglinBarterEvent{}, &protocol.WaxedOrUnwaxedCopperEvent{}, &protocol.CodeBuilderRuntimeActionEvent{}, &protocol.CodeBuilderScoreboardEvent{}, &protocol.StriderRiddenInLavaInOverworldEvent{}, &protocol.SneakCloseToSculkSensorEvent{}, &protocol.CarefulRestorationEvent{}, &protocol.ItemUsedEvent{}} {
		extra = append(extra, &packet.Event{Event: v})
	}
	for _, v := range []protocol.InventoryTransactionData{&protocol.NormalTransactionData{}, &protocol.MismatchTransactionData{}, &protocol.UseItemTransactionData{}, &protocol.UseItemOnEntityTransactionData{}, &protocol.ReleaseItemTransactionData{}} {
		extra = append(extra, &packet.InventoryTransaction{TransactionData: v})
	}
	for _, v := range []protocol.ShapeData{&protocol.LastShape{}, &protocol.ArrowShape{}, &protocol.TextShape{}, &protocol.BoxShape{}, &protocol.LineShape{}, &protocol.SphereShape{}, &protocol.CylinderShape{}, &protocol.PyramidShape{}, &protocol.EllipsoidShape{}, &protocol.ConeShape{}} {
		extra = append(extra, &packet.PrimitiveShapes{Shapes: []protocol.PrimitiveShape{{ExtraShapeData: v}}})
	}
	for _, v := range []protocol.StackRequestAction{&protocol.TakeStackRequestAction{}, &protocol.PlaceStackRequestAction{}, &protocol.SwapStackRequestAction{}, &protocol.DropStackRequestAction{}, &protocol.DestroyStackRequestAction{}, &protocol.ConsumeStackRequestAction{}, &protocol.CreateStackRequestAction{}, &protocol.LabTableCombineStackRequestAction{}, &protocol.BeaconPaymentStackRequestAction{}, &protocol.MineBlockStackRequestAction{}, &protocol.CraftRecipeStackRequestAction{}, &protocol.AutoCraftRecipeStackRequestAction{}, &protocol.CraftCreativeStackRequestAction{}, &protocol.CraftRecipeOptionalStackRequestAction{}, &protocol.CraftGrindstoneRecipeStackRequestAction{}, &protocol.CraftLoomRecipeStackRequestAction{}, &protocol.CraftDiscPressStackRequestAction{}, &protocol.CraftNonImplementedStackRequestAction{}, &protocol.CraftResultsDeprecatedStackRequestAction{}} {
		extra = append(extra, &packet.ItemStackRequest{Requests: []protocol.ItemStackRequest{{Actions: []protocol.StackRequestAction{v}}}})
	}
	return extra
}
func corpus() {
	s, c := packet.NewServerPool(), packet.NewClientPool()
	for id := uint32(0); id < 1024; id++ {
		f := s[id]
		if f == nil {
			f = c[id]
		}
		if f == nil {
			continue
		}
		found := false
		for seed := 0; seed <= 2; seed++ {
			if b := encode(f(), seed); len(b) > 0 {
				fmt.Printf("%d %s %t %t %x\n", id, reflect.TypeOf(f()).Elem().Name(), c[id] != nil, s[id] != nil, b)
				found = true
			}
		}
		if !found {
			fmt.Fprintf(os.Stderr, "missing %T\n", f())
		}
	}
	for _, pk := range variants() {
		id := pk.ID()
		fmt.Printf("%d %s %t %t %x\n", id, reflect.TypeOf(pk).Elem().Name(), c[id] != nil, s[id] != nil, encode(pk, -1))
	}
}
func main() {
	if len(os.Args) == 1 {
		corpus()
		return
	}
	b, err := hex.DecodeString(os.Args[1])
	if err != nil {
		panic(err)
	}
	r := bytes.NewBuffer(b)
	var h packet.Header
	if err := h.Read(r); err != nil {
		panic(err)
	}
	f := packet.NewServerPool()[h.PacketID]
	if f == nil {
		f = packet.NewClientPool()[h.PacketID]
	}
	pk := f()
	pk.Marshal(protocol.NewReader(r, 0, true))
	if r.Len() != 0 {
		panic("trailing data")
	}
	out := new(bytes.Buffer)
	if err := h.Write(out); err != nil {
		panic(err)
	}
	pk.Marshal(protocol.NewWriter(out, 0))
	fmt.Printf("%x\n", out.Bytes())
}
