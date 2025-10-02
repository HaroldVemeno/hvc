use std::io::Read;
use crate::util::*;

pub struct BitReader<'a> {
    inp: &'a mut dyn Read,
    buf: u64,
    size: u32
}

impl<'a> BitReader<'a> {
    pub fn new(inp: &'a mut dyn Read) -> Self {
        BitReader {
            inp,
            buf: 0,
            size: 0
        }
    }

    pub fn read(&mut self, mut s: u32) -> Result<u64> {
        assert!(s <= 64);
        let mut r = 0u64;
        let mut o = 0;
        if s > self.size {
            if self.size > 0 {
                r = self.buf;
                o += self.size;
                s -= self.size;
            }
            self.buf = 0;
            self.size = 0;
            let mut read_buf = [0u8; 8];
            let rs = self.inp.read(&mut read_buf)? as u32;
            if rs*8 < s {
                return Err("Not enough bits in input to decode".into());
            }
            self.buf = u64::from_le_bytes(read_buf);
            self.size = 8*rs;
        }
        if s == 64 {
            r = self.buf;
            self.size = 0;
            self.buf = 0;
            Ok(r)
        } else {
            r |= (self.buf & ((1 << s) - 1)) << o;
            self.buf >>= s;
            self.size -= s;
            Ok(r)
        }
    }
}

