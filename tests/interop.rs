use anyhow::{Context, Result, ensure};
use rustytunnel::{protocol::*, resource::Pack, *};
use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    time::timeout,
};
fn go() -> Command {
    let mut cmd =
        Command::new(std::env::var_os("GOPHERTUNNEL_PEER").expect("set GOPHERTUNNEL_PEER"));
    cmd.kill_on_drop(true);
    cmd
}
async fn receive(c: &Conn, want: &str) -> Result<()> {
    loop {
        if let AnyPacket::Text(t) = c.read_packet().await? {
            ensure!(t.message == want, "unexpected message");
            return Ok(());
        }
    }
}
async fn send(c: &Conn, msg: &str) -> Result<()> {
    c.write_packet(&Text {
        message: msg.into(),
        ..Default::default()
    })
    .await
}
#[tokio::test]
#[ignore = "requires Go peer"]
async fn rust_dials_go() -> Result<()> {
    timeout(Duration::from_secs(25), async {
        let mut peer = go().arg("serve").stdout(Stdio::piped()).spawn()?;
        let addr = BufReader::new(peer.stdout.take().unwrap())
            .lines()
            .next_line()
            .await?
            .context("Go server quit")?;
        let mut c = dial(&format!("http://{addr}"))
            .await
            .context("Rust login")?;
        c.do_spawn().await.context("Rust spawn")?;
        ensure!(
            c.game.start.world_name == "Go"
                && c.game.start.entity_runtime_id == 44
                && c.packs.len() == 1,
            "unexpected game data"
        );
        send(&c, "from Rust").await?;
        receive(&c, "from Go").await?;
        send(&c, "ack").await?;
        ensure!(peer.wait().await?.success(), "Go peer failed");
        Ok(())
    })
    .await?
}
#[tokio::test]
#[ignore = "requires Go peer"]
async fn go_dials_rust() -> Result<()> {
    timeout(Duration::from_secs(25),async{
let mut cfg=ListenConfig::offline();cfg.packs.push(Pack::read_path("parity/testdata/pack")?);cfg.chunk_size=64;cfg.compression=batch::Compression::Snappy;cfg.threshold=0;
let l=cfg.listen("127.0.0.1:0".parse()?)?;
let address=format!("http://{}",l.local_addr().unwrap());
let mut peer=go().arg("dial").arg(&address).spawn()?;
let mut c=tokio::select!{c=l.accept()=>c.context("Rust accept")?,res=peer.wait()=>anyhow::bail!("Go exited early: {res:?}")};
let mut game=GameData::default();game.start.world_name="Rust".into();
c.start_game(game).await.context("Rust start_game")?;
receive(&c,"from Go").await?;send(&c,"from Rust").await?;receive(&c,"ack").await?;
ensure!(peer.wait().await?.success(),"Go peer failed");Ok(())
}).await?
}
