use anyhow::{Context, Result};
use rustytunnel::{protocol::*, *};
use std::time::Duration;
#[tokio::test]
async fn nethernet_session() -> Result<()> {
    let listener = ListenConfig::offline().listen("127.0.0.1:0".parse()?)?;
    let address = format!(
        "http://{}",
        listener.local_addr().context("missing address")?
    );
    assert_eq!(ping(&address).await?.protocol, i64::from(CURRENT_PROTOCOL));
    let server = async {
        let mut conn = listener.accept().await.context("server login")?;
        assert_eq!(conn.identity.display_name, "Alice");
        conn.start_game(GameData::default())
            .await
            .context("server spawn")?;
        let msg = conn.read_raw().await?.parse::<Text>()?;
        conn.write_packet(&msg).await?;
        Ok::<_, anyhow::Error>(conn)
    };
    let client = async {
        let mut conn = Dialer::offline("Alice")
            .dial(&address)
            .await
            .context("client login")?;
        conn.do_spawn().await.context("client spawn")?;
        conn.write_packet(&Text {
            message: "hello".into(),
            ..Default::default()
        })
        .await?;
        loop {
            if let AnyPacket::Text(msg) = conn.read_packet().await? {
                assert_eq!(msg.message, "hello");
                break;
            }
        }
        Ok::<_, anyhow::Error>(conn)
    };
    let (server, client) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::try_join!(server, client)
    })
    .await??;
    let _ = tokio::join!(server.close(), client.close());
    Ok(())
}

#[tokio::test]
async fn pack_cache_roundtrip() -> Result<()> {
    use resource::{DirectoryCache, Pack, PackCache};
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let cache = DirectoryCache(dir.clone());
    let pack = Pack::read_path("parity/testdata/pack")?;
    let mut info = pack.info();
    assert!(cache.load(&info).await?.is_none());
    cache.store(&pack).await?;
    let cached = cache.load(&info).await?.context("cache miss")?;
    assert_eq!(pack.checksum(), cached.checksum());
    info.size += 1;
    assert!(cache.load(&info).await?.is_none());
    tokio::fs::remove_dir_all(dir).await?;
    Ok(())
}

#[tokio::test]
async fn admission_rejects_before_spawn() -> Result<()> {
    let mut cfg = ListenConfig::offline();
    cfg.allow = Some(std::sync::Arc::new(|p| {
        Err(format!("denied {}", p.identity.display_name))
    }));
    let listener = cfg.listen("127.0.0.1:0".parse()?)?;
    let address = format!("http://{}", listener.local_addr().unwrap());
    let dialer = Dialer::offline("Guest");
    let (server, client) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(listener.accept(), dialer.dial(&address))
    })
    .await?;
    assert!(server.err().unwrap().to_string().contains("denied Guest"));
    assert!(client.is_err());
    Ok(())
}

#[tokio::test]
async fn transfer_before_spawn() -> Result<()> {
    let listener = ListenConfig::offline().listen("127.0.0.1:0".parse()?)?;
    let address = format!("http://{}", listener.local_addr().unwrap());
    let dialer = Dialer::offline("Guest");
    tokio::time::timeout(Duration::from_secs(10), async {
        let (server, mut client) = tokio::try_join!(listener.accept(), dialer.dial(&address))?;
        let transfer = Transfer {
            address: "example.invalid".into(),
            port: 19132,
            ..Default::default()
        };
        server
            .write_batch(&[
                StartGame::default().to_packet()?,
                PlayStatus { status: 3 }.to_packet()?,
                transfer.to_packet()?,
            ])
            .await?;
        assert_eq!(client.spawn_or_transfer().await?, Some(transfer));
        assert!(client.do_spawn().await.is_err());
        let _ = tokio::join!(server.close(), client.close());
        Ok(())
    })
    .await?
}
