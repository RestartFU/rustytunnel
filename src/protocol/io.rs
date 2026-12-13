use super::*;
use crate::nbt::{Encoding, Tag};

#[derive(Debug)]
pub struct Io<'a> {
    input: Option<&'a [u8]>,
    output: Vec<u8>,
    pub shield_id: i32,
    pub slice_limit: usize,
}
macro_rules! fixed {
    ($($name:ident: $ty:ty),*) => {
        $(pub fn $name(&mut self, value: &mut $ty) -> Result<()> {
            if self.reading() {
                *value = <$ty>::from_le_bytes(self.array()?);
            } else {
                self.write(&value.to_le_bytes());
            }
            Ok(())
        })*
    };
}
impl<'a> Io<'a> {
    pub fn writer() -> Self {
        Self {
            input: None,
            output: Vec::new(),
            shield_id: 0,
            slice_limit: usize::MAX,
        }
    }
    pub fn reader(b: &'a [u8]) -> Self {
        Self {
            input: Some(b),
            slice_limit: 1024,
            ..Self::writer()
        }
    }
    pub fn reading(&self) -> bool {
        self.input.is_some()
    }
    pub fn remaining(&self) -> usize {
        self.input.unwrap_or_default().len()
    }
    pub fn finish(self) -> Vec<u8> {
        self.output
    }
    pub fn write(&mut self, b: &[u8]) {
        self.output.extend_from_slice(b)
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        self.input
            .as_mut()
            .context("not a reader")?
            .split_off(..n)
            .context("unexpected end of packet")
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into()?)
    }
    fixed!(u8:u8,i8:i8,u16:u16,i16:i16,u32:u32,i32:i32,u64:u64,i64:i64,f32:f32,f64:f64);
    pub fn be_i32(&mut self, v: &mut i32) -> Result<()> {
        if self.reading() {
            *v = i32::from_be_bytes(self.array()?)
        } else {
            self.write(&v.to_be_bytes())
        }
        Ok(())
    }
    pub fn bool(&mut self, v: &mut bool) -> Result<()> {
        let mut b = u8::from(*v);
        self.u8(&mut b)?;
        *v = b != 0;
        Ok(())
    }
    pub fn unsigned(&mut self, value: &mut u128, bits: usize) -> Result<()> {
        ensure!((1..=128).contains(&bits), "invalid bit count");
        if self.reading() {
            *value = 0;
            for i in (0..bits).step_by(7) {
                let b = self.take(1)?[0];
                ensure!(
                    bits - i >= 7 || (b & 127) < (1 << (bits - i)),
                    "varint overflow"
                );
                *value |= u128::from(b & 127) << i;
                if b & 128 == 0 {
                    return Ok(());
                }
            }
            bail!("unterminated varint")
        }
        ensure!(bits == 128 || *value < (1 << bits), "varint overflow");
        let mut n = *value;
        while n >= 128 {
            self.output.push(n as u8 | 128);
            n >>= 7
        }
        self.output.push(n as u8);
        Ok(())
    }
    pub fn var_u32(&mut self, v: &mut u32) -> Result<()> {
        let mut n = *v as u128;
        self.unsigned(&mut n, 32)?;
        *v = n as u32;
        Ok(())
    }
    pub fn var_u64(&mut self, v: &mut u64) -> Result<()> {
        let mut n = *v as u128;
        self.unsigned(&mut n, 64)?;
        *v = n as u64;
        Ok(())
    }
    pub fn var_i32(&mut self, v: &mut i32) -> Result<()> {
        let mut n = ((*v << 1) ^ (*v >> 31)) as u32;
        self.var_u32(&mut n)?;
        *v = (n >> 1) as i32 ^ -((n & 1) as i32);
        Ok(())
    }
    pub fn var_i64(&mut self, v: &mut i64) -> Result<()> {
        let mut n = ((*v << 1) ^ (*v >> 63)) as u64;
        self.var_u64(&mut n)?;
        *v = (n >> 1) as i64 ^ -((n & 1) as i64);
        Ok(())
    }
    pub fn bytes(&mut self, v: &mut Vec<u8>) -> Result<()> {
        if self.reading() {
            *v = self.take(self.remaining())?.to_vec()
        } else {
            self.write(v)
        }
        Ok(())
    }
    pub fn byte_slice(&mut self, v: &mut Vec<u8>) -> Result<()> {
        let mut n = v.len().try_into()?;
        self.var_u32(&mut n)?;
        if self.reading() {
            *v = self.take(n as usize)?.to_vec()
        } else {
            self.write(v)
        }
        Ok(())
    }
    pub fn string(&mut self, v: &mut String) -> Result<()> {
        let mut n = v.len().try_into()?;
        self.var_u32(&mut n)?;
        self.string_n(v, n as usize)
    }
    pub fn string_utf(&mut self, v: &mut String) -> Result<()> {
        let mut n = v.len().try_into()?;
        self.i16(&mut n)?;
        self.string_n(v, n.try_into()?)
    }
    pub fn string_n(&mut self, v: &mut String, n: usize) -> Result<()> {
        if self.reading() {
            *v = std::str::from_utf8(self.take(n)?)?.to_owned()
        } else {
            self.write(v.as_bytes())
        }
        Ok(())
    }
    pub fn uuid(&mut self, v: &mut Uuid) -> Result<()> {
        let mut b = *v.as_bytes();
        if self.reading() {
            b = self.array()?
        }
        b[..8].reverse();
        b[8..].reverse();
        if self.reading() {
            *v = Uuid::from_bytes(b)
        } else {
            self.write(&b)
        }
        Ok(())
    }
    pub fn angle(&mut self, v: &mut f32) -> Result<()> {
        let mut b = (*v / (360. / 256.)) as i32 as u8;
        self.u8(&mut b)?;
        *v = b as f32 * (360. / 256.);
        Ok(())
    }
    pub fn vec3(&mut self, v: &mut Vec3) -> Result<()> {
        v.iter_mut().try_for_each(|x| self.f32(x))
    }
    pub fn vec2(&mut self, v: &mut Vec2) -> Result<()> {
        v.iter_mut().try_for_each(|x| self.f32(x))
    }
    pub fn block_pos(&mut self, v: &mut BlockPos) -> Result<()> {
        v.iter_mut().try_for_each(|x| self.var_i32(x))
    }
    pub fn chunk_pos(&mut self, v: &mut ChunkPos) -> Result<()> {
        v.iter_mut().try_for_each(|x| self.var_i32(x))
    }
    pub fn sub_chunk_pos(&mut self, v: &mut SubChunkPos) -> Result<()> {
        v.iter_mut().try_for_each(|x| self.i32(x))
    }
    pub fn sound_pos(&mut self, v: &mut Vec3) -> Result<()> {
        let mut p = v.map(|x| (x * 8.) as i32);
        self.block_pos(&mut p)?;
        *v = p.map(|x| x as f32 / 8.);
        Ok(())
    }
    pub fn rgba(&mut self, v: &mut Rgba) -> Result<()> {
        if self.reading() {
            *v = self.array()?
        } else {
            self.write(v)
        }
        Ok(())
    }
    pub fn be_argb(&mut self, v: &mut Rgba) -> Result<()> {
        let mut b = [v[2], v[1], v[0], v[3]];
        self.rgba(&mut b)?;
        *v = [b[2], b[1], b[0], b[3]];
        Ok(())
    }
    pub fn int32_rgba(&mut self, v: &mut Rgba) -> Result<()> {
        for b in v {
            let mut i = *b as i32;
            self.i32(&mut i)?;
            *b = i as u8
        }
        Ok(())
    }
    pub fn rgb(&mut self, v: &mut Rgba) -> Result<()> {
        for b in &mut v[..3] {
            let mut f = *b as f32 / 255.;
            self.f32(&mut f)?;
            *b = (f * 255.) as u8
        }
        Ok(())
    }
    pub fn slice<T: Default>(
        &mut self,
        v: &mut Vec<T>,
        f: impl FnMut(&mut T, &mut Self) -> Result<()>,
    ) -> Result<()> {
        let mut n = v.len().try_into()?;
        self.var_u32(&mut n)?;
        self.elements(v, n as usize, f)
    }
    pub fn slice_u32<T: Default>(
        &mut self,
        v: &mut Vec<T>,
        f: impl FnMut(&mut T, &mut Self) -> Result<()>,
    ) -> Result<()> {
        let mut n = v.len().try_into()?;
        self.u32(&mut n)?;
        self.elements(v, n as usize, f)
    }
    pub fn slice_u8<T: Default>(
        &mut self,
        v: &mut Vec<T>,
        f: impl FnMut(&mut T, &mut Self) -> Result<()>,
    ) -> Result<()> {
        let mut n = v.len().try_into()?;
        self.u8(&mut n)?;
        self.elements(v, n as usize, f)
    }
    pub fn elements<T: Default>(
        &mut self,
        v: &mut Vec<T>,
        n: usize,
        mut f: impl FnMut(&mut T, &mut Self) -> Result<()>,
    ) -> Result<()> {
        ensure!(n <= self.slice_limit, "slice length {n} exceeds limit");
        if self.reading() {
            v.clear();
            for _ in 0..n {
                let mut x = T::default();
                f(&mut x, self)?;
                v.push(x)
            }
        } else {
            ensure!(v.len() == n, "invalid slice length");
            for x in v {
                f(x, self)?
            }
        }
        Ok(())
    }
    pub fn optional<T: Default>(
        &mut self,
        v: &mut Option<T>,
        f: impl FnOnce(&mut T, &mut Self) -> Result<()>,
    ) -> Result<()> {
        let mut present = v.is_some();
        self.bool(&mut present)?;
        if present {
            f(v.get_or_insert_with(T::default), self)?
        } else {
            *v = None
        }
        Ok(())
    }
    pub fn nbt(&mut self, v: &mut Compound) -> Result<()> {
        self.compound(v, Encoding::NetworkLittleEndian)
    }
    pub fn compound(&mut self, v: &mut Compound, encoding: Encoding) -> Result<()> {
        if self.reading() {
            let tag = Tag::read(self.input.as_mut().unwrap(), encoding)?;
            let Value::Compound(c) = tag.value else {
                bail!("expected compound")
            };
            *v = c
        } else {
            Tag::new(Value::Compound(v.clone())).write(&mut self.output, encoding)?
        }
        Ok(())
    }
    pub fn nbt_list(&mut self, v: &mut Vec<Value>) -> Result<()> {
        if self.reading() {
            let tag = Tag::read(self.input.as_mut().unwrap(), Encoding::NetworkLittleEndian)?;
            let Value::List(c) = tag.value else {
                bail!("expected list")
            };
            *v = c
        } else {
            Tag::new(Value::List(v.clone()))
                .write(&mut self.output, Encoding::NetworkLittleEndian)?
        }
        Ok(())
    }
}
