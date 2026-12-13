package main

import (
	"context"
	"fmt"
	"github.com/df-mc/go-nethernet/endpoint"
	"github.com/sandertv/gophertunnel/minecraft"
	"github.com/sandertv/gophertunnel/minecraft/protocol/packet"
	"github.com/sandertv/gophertunnel/minecraft/resource"
	"os"
	"time"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}
func send(c *minecraft.Conn, s string) {
	check(c.WritePacket(&packet.Text{TextType: packet.TextTypeRaw, Message: s}))
	check(c.Flush())
}
func receive(c *minecraft.Conn, want string) {
	for {
		pk, err := c.ReadPacket()
		check(err)
		if msg, ok := pk.(*packet.Text); ok {
			if msg.Message != want {
				panic("message mismatch")
			}
			return
		}
	}
}
func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	switch os.Args[1] {
	case "serve":
		h, err := endpoint.Serve("127.0.0.1:0")
		check(err)
		defer h.Close()
		pack, err := resource.ReadPath("parity/testdata/pack")
		check(err)
		cfg := minecraft.ListenConfig{AuthenticationDisabled: true, ResourcePacks: []*resource.Pack{pack}}
		l, err := cfg.ListenNetwork(minecraft.NetherNet{Signaling: h}, h.NetworkID())
		check(err)
		defer l.Close()
		fmt.Println(h.Addr())
		raw, err := l.Accept()
		check(err)
		c := raw.(*minecraft.Conn)
		defer c.Close()
		check(c.StartGame(minecraft.GameData{WorldName: "Go", EntityRuntimeID: 44, EntityUniqueID: 44}))
		receive(c, "from Rust")
		send(c, "from Go")
		receive(c, "ack")
	case "dial":
		c, err := (minecraft.Dialer{}).DialContextNetwork(ctx, minecraft.NetherNet{}, os.Args[2])
		check(err)
		defer c.Close()
		check(c.DoSpawn())
		if c.GameData().WorldName != "Rust" || len(c.ResourcePacks()) != 1 {
			panic("unexpected game data")
		}
		send(c, "from Go")
		receive(c, "from Rust")
		send(c, "ack")
		time.Sleep(200 * time.Millisecond)
	}
}
