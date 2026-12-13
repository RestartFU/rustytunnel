use rustytunnel::protocol::{PACKETS, RawPacket, Wire};
use std::collections::BTreeSet;
#[test]
fn gophertunnel_packets() {
    let mut seen = BTreeSet::new();
    let mut failed = BTreeSet::new();
    for line in include_str!("../parity/packets.txt").lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let bytes = hex::decode(fields[4]).unwrap();
        let packet = RawPacket::decode(&bytes).unwrap();
        let id = packet.header.id;
        let info = PACKETS.iter().find(|p| p.id == id).unwrap();
        assert_eq!(info.name, fields[1]);
        assert_eq!(info.from_client.to_string(), fields[2]);
        assert_eq!(info.from_server.to_string(), fields[3]);
        seen.insert(id);
        match packet.typed().and_then(|p| p.to_packet()?.encode()) {
            Ok(b) if b == bytes => (),
            Ok(_) => {
                failed.insert(format!("{} differs", info.name));
            }
            Err(e) => {
                failed.insert(format!("{} {e:#}", info.name));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
    assert_eq!(seen.len(), PACKETS.len());
}
