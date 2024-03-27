use clap::*;
use clio::{Input, Output};
use std::result::*;
use std::io::{Read, Write};
use std::error::Error;
use std::collections::BinaryHeap;
use std::cmp::{Ordering, Reverse};

#[derive(Debug, Parser)]
struct Args {

    #[arg(index = 1, value_parser, default_value="-")]
    file: Input,

    #[arg(short, long, value_parser, default_value="-")]
    output: Output,

    #[arg(short, long, action)]
    verbose: bool
}

#[derive(Debug)]
enum Node {
    Leaf(u8),
    INode(Box<Node>, Box<Node>),
}
use Node::*;

struct BitWriter<'a> {
    out: &'a mut dyn Write,
    buf: u64,
    size: u32
}

impl BitWriter<'_> {
    fn write(&mut self, mut w: u64, mut s: u32) {
        eprintln!("w: {:b}", w);
        eprintln!("s: {}", s);
        eprintln!("buf: {:b}", self.buf);
        eprintln!("size: {}", self.size);
        if self.size + s >= 64 {
            //todo: safety
            self.out.write(&((w << self.size) | self.buf).to_le_bytes());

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
    }

    fn write_arr(&mut self, w: &[u64], ls: u32) {
        let l = w.len();
        for i in 0..(l-1) {
            self.out.write(&((w[i] << self.size) | self.buf).to_le_bytes());
            self.buf = w[i] >> (64 - self.size);
        }
        self.write(w[l-1], ls);
    }

    fn flush(&mut self) {
        eprintln!("buf: {:b}", self.buf);
        eprintln!("size: {}", self.size);
        self.out.write(&self.buf.to_le_bytes());
        self.buf = 0;
        self.size = 0;
    }
}

struct BitReader<'a> {
    inp: &'a mut dyn Read,
    buf: u64,
    size: u32
}

impl BitReader<'_> {
    // TODO: yes all
    fn read(&mut self, mut s: u32) -> (u64, u32) {
        todo!()
    }

}

impl Node {

    fn write_to(&self, out: &mut BitWriter) -> () {
        match self {
            Leaf(c) => {
                out.write(0, 1);
                out.write(*c as u64, 8);
            }
            INode(a, b) => {
                out.write(1, 1);
                a.write_to(out);
                b.write_to(out);
            }
        }
    }

    fn mkconv(&self, conv: &mut [(u64, u32); 256], prefix: u64, used: u32) {
        match self {
            Leaf(c) => {
                conv[*c as usize] = (prefix, used)
            }
            INode(a, b) => {
                a.mkconv(conv, prefix              , used + 1);
                b.mkconv(conv, prefix | (1 << used), used + 1);
            }
        }
    }
}


#[derive(Debug)]
struct PrefixTree {
    weight: u32,
    node: Box<Node>
}

impl PartialEq for PrefixTree {
    fn eq(&self, other: &Self) -> bool {
        self.weight == other.weight
    }
}

impl Eq for PrefixTree {}

impl PartialOrd for PrefixTree {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PrefixTree {
    fn cmp(&self, other: &Self) -> Ordering {
        Reverse(self.weight).cmp(&Reverse(other.weight))
    }
}


fn huff(mut inp: &mut dyn Read, mut out: &mut dyn Write) -> Result<(), Box<dyn Error>> {

    let mut fl = String::default();
    inp.read_to_string(&mut fl)?;
    let mut counts: [u32; 256] = [0; 256];
    let mut len = 0;
    for c in fl.bytes() {
        counts[c as usize] += 1;
        len += 1;
    }
    let mut hp = BinaryHeap::<PrefixTree>::new();
    for c in 0..255 {
        if counts[c] > 0 {
            hp.push(PrefixTree{weight: counts[c], node: Box::new(Leaf(c as u8))});
        }
    }
    while hp.len() >= 2 {
        let t1 = hp.pop().ok_or("unreachable")?;
        let t2 = hp.pop().ok_or("unreachable")?;
        hp.push(PrefixTree{
            weight: t1.weight + t2.weight,
            node: Box::new(INode(t1.node, t2.node))
        })
    }

    let mut pt = hp.pop().ok_or("empty file or smth")?;


    let mut bw = BitWriter{
        out,
        buf: 0,
        size: 0,
    };

    eprintln!("{:?}", pt);

    bw.write(u64::from_le_bytes(*b"HVC HUFF"), 64);

    pt.node.write_to(&mut bw);

    bw.write(len as u64, 64);

    let mut conv: [(u64, u32); 256] = [(0, 0); 256];

    pt.node.mkconv(&mut conv, 0, 0);

    for c in fl.bytes() {
        let (ba, sz) = conv[c as usize];
        eprintln!("printed: {}", c as char);
        eprintln!("enc: {:b}", ba);
        eprintln!("sz: {}", sz);
        bw.write(ba, sz);
    }


    bw.flush();

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = Args::parse();
    eprintln!("{:?}", args);
    huff(&mut args.file, &mut args.output)?;

    Ok(())
}
