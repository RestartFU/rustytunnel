use anyhow::{Context, Result};
use rustytunnel::{Conn, Dialer, ListenConfig};
use std::{net::SocketAddr, time::Duration};
use tokio::time::timeout;

async fn forward(from: &Conn, to: &Conn) -> Result<()> {
    loop {
        to.write_raw(&from.read_raw().await?).await?;
    }
}
async fn session(mut client: Conn, remote: &str) -> Result<()> {
    let mut dialer = Dialer::offline(&client.identity.display_name);
    dialer.identity.identity = client.identity.identity;
    let mut data = client.client_data.clone();
    data["ServerAddress"] = remote.into();
    dialer.client_data = Some(data);
    let mut upstream = dialer.dial(remote).await?;
    timeout(Duration::from_secs(30), upstream.do_spawn()).await??;
    timeout(
        Duration::from_secs(30),
        client.start_game(upstream.game.clone()),
    )
    .await??;
    let result = tokio::select! {
    r=forward(&client,&upstream)=>r,
    r=forward(&upstream,&client)=>r,
    };
    let _ = tokio::join!(client.close(), upstream.close());
    result
}
#[tokio::main]
async fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let local: SocketAddr = args.next().context("expected local host:port")?.parse()?;
    anyhow::ensure!(
        local.ip().is_loopback(),
        "offline example requires a loopback address"
    );
    let remote = args.next().context("expected NetherNet URL")?;
    let listener = ListenConfig::offline().listen(local)?;
    loop {
        match listener.accept().await {
            Ok(client) => {
                let remote = remote.clone();
                tokio::spawn(async move {
                    if let Err(e) = session(client, &remote).await {
                        eprintln!("{e:#}");
                    }
                });
            }
            Err(e) => eprintln!("login failed: {e:#}"),
        }
    }
}
