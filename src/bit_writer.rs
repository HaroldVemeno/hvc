use std::io::Write;
use crate::util::*;

pub struct BitWriter<'a> {
    out: &'a mut dyn Write,
    buf: u64,
    size: u32
}

impl<'a> BitWriter<'a> {

    pub fn new(out: &'a mut dyn Write) -> Self {
        BitWriter {
            out,
            buf: 0,
            size: 0
        }
    }

    pub fn write(&mut self, mut w: u64, mut s: u32) -> Result<()> {
        assert!(s <= 64);
        while self.size + s >= 64 {
            //todo: safety
            if self.size == 64 {
                self.out.write_all(&self.buf.to_le_bytes())?;
            } else {
                self.out.write_all(&((w << self.size) | self.buf).to_le_bytes())?;
            }

            s -= 64 - self.size;
            if self.size == 0 {
                w = 0;
            } else {
                w >>= 64 - self.size;
            }

            self.buf = 0;
            self.size = 0;
        }
        self.buf |= (w & ((1 << s) - 1)) << self.size;
        self.size += s;
        Ok(())
    }
    /*
    pub fn write_arr(&mut self, w: &[u64], ls: u32) -> Result<()> {
        let l = w.len();
        for i in 0..(l-1) {
            self.out.write_all(&((w[i] << self.size) | self.buf).to_le_bytes())?;
            self.buf = w[i] >> (64 - self.size);
        }
        self.write(w[l-1], ls)
    }
    */

    pub fn flush(&mut self) -> Result<()> {
        eprintln!("buf: {:b}", self.buf);
        eprintln!("size: {}", self.size);
        self.out.write_all(&self.buf.to_le_bytes())?;
        self.buf = 0;
        self.size = 0;
        Ok(())
    }
}
