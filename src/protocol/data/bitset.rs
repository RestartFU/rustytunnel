use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bitset(pub [u8; 17]);
impl Wire for Bitset {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        ensure!(self.0[16] & 0xe0 == 0, "actor flag overflow");
        let mut end = 0;
        for group in 0..19 {
            let mut b = 0;
            for j in 0..7 {
                let i = group * 7 + j;
                b |= ((self.0[i / 8] >> (i % 8)) & 1) << j;
            }
            if b != 0 {
                end = group;
            }
        }
        if io.reading() {
            self.0.fill(0);
        }
        for group in 0..19 {
            let mut b = if group < end { 128 } else { 0 };
            for j in 0..7 {
                let i = group * 7 + j;
                b |= ((self.0[i / 8] >> (i % 8)) & 1) << j;
            }
            io.u8(&mut b)?;
            for j in 0..7 {
                let i = group * 7 + j;
                self.0[i / 8] |= ((b >> j) & 1) << (i % 8);
            }
            if b < 128 {
                return Ok(());
            }
        }
        bail!("unterminated bitset")
    }
}
