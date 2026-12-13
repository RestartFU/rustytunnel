use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, net::SocketAddr, time::Duration};
use tokio::{net::UdpSocket, time::timeout};

pub type Information = BTreeMap<String, String>;
pub async fn query(address: SocketAddr) -> Result<Information> {
    timeout(Duration::from_secs(5), async {
        let bind = if address.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = UdpSocket::bind(bind).await?;
        socket.connect(address).await?;
        let mut buf = vec![0u8; 65535];
        let mut challenge = 0i32;
        for kind in [9u8, 0] {
            let mut request = vec![0xfe, 0xfd, kind];
            let sequence = (rand::random::<u32>() & 0x7fffffff).to_be_bytes();
            request.extend(sequence);
            if kind == 0 {
                request.extend(challenge.to_be_bytes());
                request.extend([255, 255, 255, 1]);
            }
            socket.send(&request).await?;
            let n = socket.recv(&mut buf).await?;
            ensure!(
                n >= 5 && buf[0] == kind && buf[1..5] == sequence,
                "invalid Query response"
            );
            if kind == 0 {
                return parse_information(&buf[5..n]);
            }
            let number = buf[5..n]
                .split(|b| *b == 0)
                .next()
                .context("missing challenge")?;
            challenge = std::str::from_utf8(number)?.parse()?;
        }
        unreachable!()
    })
    .await?
}
pub fn parse_information(payload: &[u8]) -> Result<Information> {
    let data = std::str::from_utf8(payload.get(11..).context("short Query response")?)?;
    let (properties, players) = data.split_once("\0\x01player_\0\0").unwrap_or((data, ""));
    let mut result = BTreeMap::new();
    let mut parts = properties.split_terminator('\0');
    while let Some(key) = parts.next() {
        if key.is_empty() {
            break;
        }
        result.insert(
            key.into(),
            parts.next().context("missing Query value")?.into(),
        );
    }
    if !players.is_empty() {
        result.insert(
            "players".into(),
            players
                .split('\0')
                .take_while(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    Ok(result)
}
