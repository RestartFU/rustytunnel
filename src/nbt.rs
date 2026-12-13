use crate::protocol::Io;
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;
pub type Compound = BTreeMap<String, Value>;
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Value {
    #[default]
    End,
    Byte(u8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(Vec<Value>),
    Compound(Compound),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
    Bool(bool),
    Uint(u32),
    Strings(Vec<String>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    LittleEndian,
    BigEndian,
    NetworkLittleEndian,
    NetworkBigEndian,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    pub name: String,
    pub value: Value,
}
impl Tag {
    pub fn new(value: Value) -> Self {
        Self {
            name: String::new(),
            value,
        }
    }
    pub fn write(&self, dst: &mut Vec<u8>, encoding: Encoding) -> Result<()> {
        let mut c = Codec {
            io: Io::writer(),
            encoding,
            budget: usize::MAX,
        };
        let mut id = self.value.id();
        ensure!(id != 0, "invalid root");
        c.io.u8(&mut id)?;
        if !(encoding == Encoding::NetworkBigEndian && id == 10) {
            c.string(&mut self.name.clone())?;
        }
        c.value(id, &mut self.value.clone(), 0)?;
        dst.extend(c.io.finish());
        Ok(())
    }
    pub fn read(src: &mut &[u8], encoding: Encoding) -> Result<Self> {
        let mut c = Codec {
            io: Io::reader(src),
            encoding,
            budget: 1 << 20,
        };
        let mut id = 0;
        c.io.u8(&mut id)?;
        let mut name = String::new();
        if !(encoding == Encoding::NetworkBigEndian && id == 10) {
            c.string(&mut name)?;
        }
        let mut value = Value::empty(id)?;
        c.value(id, &mut value, 0)?;
        *src = &src[src.len() - c.io.remaining()..];
        Ok(Self { name, value })
    }
}
impl Value {
    fn id(&self) -> u8 {
        match self {
            Self::End => 0,
            Self::Byte(_) | Self::Bool(_) => 1,
            Self::Short(_) => 2,
            Self::Int(_) | Self::Uint(_) => 3,
            Self::Long(_) => 4,
            Self::Float(_) => 5,
            Self::Double(_) => 6,
            Self::ByteArray(_) => 7,
            Self::String(_) => 8,
            Self::List(_) | Self::Strings(_) => 9,
            Self::Compound(_) => 10,
            Self::IntArray(_) => 11,
            Self::LongArray(_) => 12,
        }
    }
    fn empty(id: u8) -> Result<Self> {
        Ok(match id {
            1 => Self::Byte(0),
            2 => Self::Short(0),
            3 => Self::Int(0),
            4 => Self::Long(0),
            5 => Self::Float(0.),
            6 => Self::Double(0.),
            7 => Self::ByteArray(vec![]),
            8 => Self::String(String::new()),
            9 => Self::List(vec![]),
            10 => Self::Compound(Compound::new()),
            11 => Self::IntArray(vec![]),
            12 => Self::LongArray(vec![]),
            _ => bail!("invalid NBT type {id}"),
        })
    }
}
struct Codec<'a> {
    io: Io<'a>,
    encoding: Encoding,
    budget: usize,
}
impl Codec<'_> {
    fn fixed<const N: usize>(&mut self, mut b: [u8; N]) -> Result<[u8; N]> {
        let big = matches!(
            self.encoding,
            Encoding::BigEndian | Encoding::NetworkBigEndian
        );
        if self.io.reading() {
            b = self.io.take(N)?.try_into()?;
            if big {
                b.reverse();
            }
        } else {
            let mut encoded = b;
            if big {
                encoded.reverse();
            }
            self.io.write(&encoded);
        }
        Ok(b)
    }
    fn int(&mut self, n: &mut i32) -> Result<()> {
        if self.encoding == Encoding::NetworkLittleEndian {
            self.io.var_i32(n)
        } else {
            *n = i32::from_le_bytes(self.fixed(n.to_le_bytes())?);
            Ok(())
        }
    }
    fn long(&mut self, n: &mut i64) -> Result<()> {
        if self.encoding == Encoding::NetworkLittleEndian {
            self.io.var_i64(n)
        } else {
            *n = i64::from_le_bytes(self.fixed(n.to_le_bytes())?);
            Ok(())
        }
    }
    fn string(&mut self, s: &mut String) -> Result<()> {
        if self.encoding == Encoding::NetworkLittleEndian {
            return self.io.string(s);
        }
        let n = u16::try_from(s.len())?;
        let len = u16::from_le_bytes(self.fixed(n.to_le_bytes())?);
        if self.io.reading() {
            *s = std::str::from_utf8(self.io.take(len as usize)?)?.to_owned()
        } else {
            self.io.write(s.as_bytes())
        }
        Ok(())
    }
    fn count(&mut self, n: usize) -> Result<usize> {
        let mut v = n.try_into()?;
        self.int(&mut v)?;
        let len = usize::try_from(v)?;
        self.budget = self.budget.checked_sub(len).context("NBT element limit")?;
        Ok(len)
    }
    fn value(&mut self, id: u8, v: &mut Value, depth: usize) -> Result<()> {
        ensure!(
            depth < 128 && v.id() == id,
            "invalid NBT nesting or mixed list"
        );
        match v {
            Value::End => bail!("unexpected end tag"),
            Value::Byte(b) => self.io.u8(b)?,
            Value::Bool(b) => self.io.bool(b)?,
            Value::Short(n) => *n = i16::from_le_bytes(self.fixed(n.to_le_bytes())?),
            Value::Int(n) => self.int(n)?,
            Value::Uint(n) => self.int(&mut (*n as i32))?,
            Value::Long(n) => self.long(n)?,
            Value::Float(n) => *n = f32::from_le_bytes(self.fixed(n.to_le_bytes())?),
            Value::Double(n) => *n = f64::from_le_bytes(self.fixed(n.to_le_bytes())?),
            Value::String(s) => self.string(s)?,
            Value::ByteArray(b) => {
                let mut n = b.len().try_into()?;
                self.int(&mut n)?;
                if self.io.reading() {
                    *b = self.io.take(n.try_into()?)?.to_vec()
                } else {
                    self.io.write(b)
                }
            }
            Value::IntArray(a) => {
                let n = self.count(a.len())?;
                if self.io.reading() {
                    ensure!(n <= self.io.remaining(), "truncated NBT array");
                    a.resize(n, 0);
                }
                for x in a {
                    self.int(x)?;
                }
            }
            Value::LongArray(a) => {
                let n = self.count(a.len())?;
                if self.io.reading() {
                    ensure!(n <= self.io.remaining(), "truncated NBT array");
                    a.resize(n, 0);
                }
                for x in a {
                    self.long(x)?;
                }
            }
            Value::Strings(a) => {
                self.io.u8(&mut 8)?;
                self.count(a.len())?;
                for x in a {
                    self.string(x)?;
                }
            }
            Value::List(a) => {
                let mut kind = a.first().map_or(0, Value::id);
                self.io.u8(&mut kind)?;
                let n = self.count(a.len())?;
                if self.io.reading() {
                    for _ in 0..n {
                        let mut x = Value::empty(kind)?;
                        self.value(kind, &mut x, depth + 1)?;
                        a.push(x);
                    }
                } else {
                    for x in a {
                        self.value(kind, x, depth + 1)?;
                    }
                }
            }
            Value::Compound(map) => {
                if self.io.reading() {
                    loop {
                        let mut kind = 0;
                        self.io.u8(&mut kind)?;
                        if kind == 0 {
                            break;
                        }
                        self.budget = self.budget.checked_sub(1).context("NBT element limit")?;
                        let mut x = Value::empty(kind)?;
                        let mut key = String::new();
                        self.string(&mut key)?;
                        self.value(kind, &mut x, depth + 1)?;
                        map.insert(key, x);
                    }
                } else {
                    for (name, x) in map {
                        let mut kind = x.id();
                        self.io.u8(&mut kind)?;
                        self.string(&mut name.clone())?;
                        self.value(kind, x, depth + 1)?;
                    }
                    self.io.u8(&mut 0)?;
                }
            }
        }
        Ok(())
    }
}
