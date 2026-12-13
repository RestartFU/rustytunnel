# Rustytunnel

A Rust and Tokio port of [Gophertunnel](https://github.com/Sandertv/gophertunnel/tree/cd60f72a0082432c58772131becb78b4bfe57de1) for Minecraft Bedrock **1.26.70**, protocol **2259**. The built-in network transport is [NetherNet](https://github.com/RestartFU/rs-nethernet). The library runs entirely in Rust.

## Client

```rust,no_run
use rustytunnel::{Dialer, protocol::{AnyPacket, Text}};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let dialer = Dialer::offline("Steve");
    let mut conn = dialer.dial("http://127.0.0.1:19132").await?;
    conn.do_spawn().await?;
    println!("Joined {}", conn.game.start.world_name);

    conn.write_packet(&Text {
        text_type: 1,
        source_name: conn.identity.display_name.clone(),
        message: "Hello!".into(),
        ..Text::default()
    }).await?;

    while let Ok(packet) = conn.read_packet().await {
        if let AnyPacket::Text(text) = packet {
            println!("{}", text.message);
        }
    }
    conn.close().await
}
```

## Server

```rust,no_run
use rustytunnel::{GameData, ListenConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = ListenConfig::offline().listen("127.0.0.1:19132".parse()?)?;
    let mut conn = listener.accept().await?;
    conn.start_game(GameData::default()).await?;
    println!("{} spawned", conn.identity.display_name);
    conn.close().await
}
```

Offline mode allows self-signed identities. Use it only with trusted peers. For authenticated servers, discover the production authorization environment with `service::Discovery::discover`, obtain its `verifier`, and pass it to `ListenConfig::online`. The verifier takes a snapshot of the issuer's keys. Recreate it when signing keys rotate.

The listener uses HTTP signaling and WebRTC. Call `listen_with` or `dial_with` to supply signaling such as a TLS endpoint or LAN discovery. Pass an existing connection to `ListenConfig::accept` or `Dialer::connect` to use your own `transport::Transport`. NetherNet provides encryption and frame boundaries.

## Working with packets

Each packet has its own file under [src/protocol/packet](src/protocol/packet), with its fields, packet ID, constants, and wire codec. For example, [text.rs](src/protocol/packet/text.rs) defines `Text`. Both `protocol::Text` and `protocol::packet::text::Text` refer to the same type. Shared types live in [src/protocol/data](src/protocol/data).

Use scoped constants when names overlap. For example, `protocol::data::ability::constants::ABILITY_BUILD` is a bit mask (1), while `protocol::packet::request_ability::constants::ABILITY_BUILD` is a request ID (0). The existing `protocol::constants` imports remain available.

- `protocol::PACKETS` lists all 249 IDs, packet names, and permitted directions in the pinned Go pools. Concrete types implement `Packet` and `Wire`.
- `Conn::read_packet` returns an `AnyPacket`. Unknown IDs retain their payloads. Use `read_raw` and `write_raw` to preserve subclient headers and arbitrary payloads while forwarding. `write_packet` sends immediately and `write_batch` groups several packets.
- `Dialer::dial` completes login and resource-pack negotiation. Call `do_spawn` to receive game data and finish spawning. For servers that redirect during spawn, `spawn_or_transfer` returns `Some(Transfer)` for a redirect or `None` once spawned. The caller decides whether to connect to the destination. Server connections use `start_game`. Wrap these futures in `tokio::time::timeout` to impose an application deadline.
- `resource::Pack` reads directories, archives, and URLs. Set `ListenConfig::packs` for delivery or supply an `Arc<resource::DirectoryCache>` through `Dialer::pack_cache` for reuse. The default total client pack limit is 512 MiB.
- `nbt` supports little-endian, big-endian, and both network encodings. `batch` provides Deflate, Snappy, uncompressed batches, and optional Bedrock packet encryption for custom transports.
- `auth`, `service`, and `realms` provide clients for device sign-in, Xbox sessions, PlayFab, multiplayer tokens, Gatherings, and Realms. Applications own token storage and refresh. `text` exposes formatting helpers. `query` implements the separate Bedrock server information protocol.

Run the local offline proxy with `cargo run --example proxy -- 127.0.0.1:19132 http://127.0.0.1:19133`. It forwards packets after spawn. It does not redistribute the upstream server's resource packs or forward credentials.

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
sh parity/check.sh
```

Normal tests use the committed Go packet corpus and a Rust-to-Rust NetherNet session. The parity script additionally requires Go 1.25 or later and [Rust Anything](https://github.com/erkamyaman/rust-anything) 5.3.1. It regenerates the fixtures, checks them against the committed bytes, runs a Go client and server against Rust over loopback, then records and replays every distinct packet input. Go is only used for comparison.

The tests cover offline login, resource-pack transfer, spawning, and bidirectional chat. A fixture per packet ID does not cover every possible field combination. A manual NetherNet session verified Microsoft and Xbox sign-in, Minecraft authorization, pack downloads, and spawn on a live 1.26.70 server. The suite does not test live services or a retail client. The crate targets the pinned protocol only. Its API is native Rust and does not implement every Go extension hook.

## License

MIT. The protocol layouts, formatting tables, and default skin JSON derive from Gophertunnel. See [LICENSE](LICENSE).
