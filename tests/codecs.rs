use anyhow::Result;
use rustytunnel::{
    batch::{BatchCodec, Compression},
    login,
    nbt::{Encoding, Tag, Value},
    protocol::*,
    query, realms,
    service::Discovery,
    text,
};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn varints_and_overflow() -> Result<()> {
    let mut io = Io::writer();
    for mut value in [0, 1, -1, i64::MIN, i64::MAX] {
        io.var_i64(&mut value)?;
    }
    let encoded = io.finish();
    let mut io = Io::reader(&encoded);
    for value in [0, 1, -1, i64::MIN, i64::MAX] {
        let mut actual = 0;
        io.var_i64(&mut actual)?;
        assert_eq!(actual, value);
    }
    assert_eq!(io.remaining(), 0);
    for bytes in [&[0xff, 0xff, 0xff, 0xff, 0x10][..], &[0x80], &[0xff; 5]] {
        assert!(Io::reader(bytes).var_u32(&mut 0).is_err());
    }
    Ok(())
}

#[test]
fn header_and_unknown_packets() -> Result<()> {
    let raw = RawPacket {
        header: Header {
            id: 999,
            sender: 3,
            target: 2,
        },
        payload: vec![0xff, 0, 42],
    };
    assert_eq!(RawPacket::decode(&raw.encode()?)?, raw);
    assert_eq!(raw.typed()?, AnyPacket::Unknown(999, raw.payload));
    assert!(
        Header {
            id: 1024,
            ..Default::default()
        }
        .encode()
        .is_err()
    );
    assert!(Text::default().encode().is_err());
    Ok(())
}

#[test]
fn encrypted_batches_are_stateful_and_bounded() -> Result<()> {
    let packets = [
        PlayStatus { status: 3 }.to_packet()?,
        Text {
            message: "large".repeat(1000),
            ..Default::default()
        }
        .to_packet()?,
    ];
    for algorithm in [Compression::None, Compression::Deflate, Compression::Snappy] {
        for threshold in [0, usize::MAX] {
            let make = || {
                let mut codec = BatchCodec::default();
                codec.compression = Some((algorithm, threshold));
                codec.enable_encryption([7; 32]);
                codec
            };
            let mut a = make();
            let mut b = make();
            let first = a.encode(&packets)?;
            let second = a.encode(&packets)?;
            assert_ne!(first, second);
            assert_eq!(b.decode(&first)?, packets);
            assert_eq!(b.decode(&second)?, packets);
            assert!(b.decode(&first).is_err());
            let mut corrupt = first.clone();
            corrupt[0] ^= 1;
            assert!(make().decode(&corrupt).is_err());
            let mut small = make();
            small.max_size = 100;
            assert!(small.decode(&first).is_err());
            let mut limited = make();
            limited.max_packets = 1;
            assert!(limited.decode(&first).is_err());
        }
    }
    let mut codec = BatchCodec::default();
    for bad in [vec![5, 0], vec![0], vec![255; 10]] {
        assert!(codec.decode(&bad).is_err());
    }
    Ok(())
}

#[test]
fn nbt_encodings_and_invalid_lists() -> Result<()> {
    let value = Value::Compound(BTreeMap::from([
        ("byte".into(), Value::Byte(231)),
        ("short".into(), Value::Short(-32)),
        ("int".into(), Value::Int(-67)),
        ("long".into(), Value::Long(i64::MAX)),
        (
            "floats".into(),
            Value::List(vec![Value::Float(-0.5), Value::Float(1.25)]),
        ),
        ("double".into(), Value::Double(98.5)),
        ("data".into(), Value::ByteArray(vec![0, 1, 2])),
        ("str".into(), Value::String("🐡".into())),
        ("i".into(), Value::IntArray(vec![i32::MIN, 0, i32::MAX])),
        ("l".into(), Value::LongArray(vec![i64::MIN, 9, i64::MAX])),
    ]));
    for encoding in [
        Encoding::LittleEndian,
        Encoding::BigEndian,
        Encoding::NetworkLittleEndian,
        Encoding::NetworkBigEndian,
    ] {
        let tag = Tag::new(value.clone());
        let mut bytes = vec![];
        tag.write(&mut bytes, encoding)?;
        for n in 0..bytes.len() {
            assert!(Tag::read(&mut &bytes[..n], encoding).is_err());
        }
        bytes.push(42);
        let mut src = &bytes[..];
        assert_eq!(Tag::read(&mut src, encoding)?, tag);
        assert_eq!(src, &[42]);
    }
    let mixed = Tag::new(Value::List(vec![Value::Byte(4), Value::Int(3)]));
    assert!(mixed.write(&mut vec![], Encoding::LittleEndian).is_err());
    Ok(())
}

#[test]
fn shield_and_metadata() -> Result<()> {
    let mut item = ItemInstance {
        stack_network_id: 8,
        stack: ItemStack {
            item_type: ItemType {
                network_id: 395,
                metadata_value: 2,
            },
            blocking_tick: 123,
            can_break: vec!["stone".into()],
            count: 1,
            nbt_data: BTreeMap::from([("damage".into(), Value::Short(5))]),
            ..Default::default()
        },
    };
    let mut io = Io::writer();
    io.shield_id = 395;
    item.marshal(&mut io)?;
    let data = io.finish();
    let mut io = Io::reader(&data);
    io.shield_id = 395;
    let mut decoded = ItemInstance::default();
    decoded.marshal(&mut io)?;
    assert_eq!(decoded, item);
    assert_eq!(io.remaining(), 0);
    let map = EntityMetadata::from([
        (1, Metadata::Byte(3)),
        (7, Metadata::Int(-55)),
        (11, Metadata::BlockPos([-2, 100, 1])),
        (12, Metadata::Vec3([1., 2., 3.])),
        (14, Metadata::Long(i64::MIN)),
    ]);
    assert_eq!(EntityMetadata::decode(&map.encode()?)?, map);
    Ok(())
}
#[test]
fn limits_and_flags() -> Result<()> {
    let items = ItemRegistry {
        items: vec![ItemEntry::default(); 1025],
    }
    .to_packet()?;
    assert!(items.parse::<ItemRegistry>().is_err());
    assert_eq!(
        items.parse_with_limit::<ItemRegistry>(2048)?.items.len(),
        1025
    );
    let mut input = PlayerAuthInput {
        input_data: vec![0, 1, 65],
        ..Default::default()
    };
    assert_eq!(PlayerAuthInput::decode(&input.encode()?)?, input);
    input.input_data.push(0);
    assert!(input.encode().is_err());
    let mut flags = Bitset::default();
    flags.0[16] = 16;
    assert_eq!(Bitset::decode(&flags.encode()?)?, flags);
    flags.0[16] = 32;
    assert!(flags.encode().is_err());
    Ok(())
}

#[test]
fn signed_login_and_key_exchange() -> Result<()> {
    let identity = login::IdentityData::offline("Steve");
    let client = login::client_data("127.0.0.1:19132", "Steve");
    let key = login::generate_key();
    let server = login::generate_key();
    for legacy in [false, true] {
        let mut request = login::encode_offline(&identity, &client, &key, legacy)?;
        let parsed = login::parse(&request, None)?;
        assert!(!parsed.authenticated);
        assert_eq!(parsed.identity, identity);
        assert_eq!(parsed.key, key.public_key());
        let verifier = login::TokenVerifier::new(
            "https://example.invalid/".into(),
            jsonwebtoken::jwk::JwkSet { keys: Vec::new() },
        );
        assert!(login::parse(&request, Some(&verifier)).is_err());
        let n = request.len();
        request[n - 10] ^= 1;
        assert!(login::parse(&request, None).is_err());
    }
    let (jwt, expected) = login::handshake(&server, &key.public_key())?;
    assert_eq!(login::accept_handshake(&key, &jwt)?, expected);
    assert_ne!(
        login::accept_handshake(&login::generate_key(), &jwt)?,
        expected
    );
    Ok(())
}

#[test]
fn formatting_and_services() -> Result<()> {
    assert_eq!(text::colour("<red>A<b>B</b>C</red>"), "§r§cA§r§c§lB§r§cC§r");
    assert_eq!(text::clean("hello§a!§z"), "hello!§z");
    assert_eq!(text::ansi("§lBold§r"), "\x1b[1mBold\x1b[m");
    assert_eq!(realms::version_candidates("1.26.1.2"), ["1.26.1", "1.26.0"]);
    let discovery: Discovery = serde_json::from_value(
        json!({"serviceEnvironments":{"auth":{"prod":{"serviceUri":"https://example.invalid/","issuer":"https://example.invalid/","playFabTitleId":"abcd"}}}}),
    )?;
    assert_eq!(
        discovery.authorization()?.config("ticket")["device"]["playFabTitleId"],
        "abcd"
    );
    let info = query::parse_information(
        b"SPLITNUM\0\x80\0hostname\0sample\0\0\x01player_\0\0Steve\0Alex\0\0",
    )?;
    assert_eq!(info["hostname"], "sample");
    assert_eq!(info["players"], "Steve, Alex");
    Ok(())
}

#[test]
fn production_discovery_spelling_and_issuer() -> Result<()> {
    let discovery: Discovery = serde_json::from_value(
        json!({"serviceEnvironments":{"auth":{"prod":{"serviceUri":"https://example.invalid","issuer":"https://example.invalid","playfabTitleId":"20CA2"}}}}),
    )?;
    let env = discovery.authorization()?;
    assert_eq!(env.play_fab_title_id, "20CA2");
    assert_eq!(env.issuer, "https://example.invalid/");
    Ok(())
}

#[test]
fn packet_module_paths_and_constants() -> Result<()> {
    let message: Text = packet::text::Text {
        message: "hello".into(),
        ..Default::default()
    };
    assert_eq!(packet::Text::ID, message.to_packet()?.header.id);
    assert_eq!(data::ability::constants::ABILITY_BUILD, 1);
    assert_eq!(packet::request_ability::constants::ABILITY_BUILD, 0);
    assert_eq!(constants::ABILITY_BUILD, 0);
    assert_eq!(packet::level_sound_event::constants::SOUND_EVENT_HIT, "hit");
    Ok(())
}
