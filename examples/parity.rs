use rustytunnel::protocol::{RawPacket, Wire};
fn main() -> anyhow::Result<()> {
    let data = hex::decode(std::env::args().nth(1).unwrap())?;
    let raw = RawPacket::decode(&data)?;
    let mut packet = raw.typed()?.to_packet()?;
    packet.header = raw.header;
    println!("{}", hex::encode(packet.encode()?));
    Ok(())
}
