
use std::array;
use std::io::{Read, Write, BufReader, BufWriter};
use std::collections::BinaryHeap;
use std::cmp::{Ordering, Reverse};

use crate::util::*;
use crate::bit_writer::*;
use crate::bit_reader::*;

#[derive(Debug)]
enum Node {
    Leaf(u8),
    INode(Box<Node>, Box<Node>),
}

#[derive(Debug)]
struct PrefixTree {
    weight: u32,
    node: Box<Node>
}
#[derive(Debug, Default, Clone, Copy)]
struct Flat {
    out: u64,
    os: u16,
    next: u16,
}

impl Flat {
    fn write(&self, out: &mut dyn Write) -> Result<()> {
        let bts = &self.out.to_le_bytes()[0..((self.os/8) as usize)];
        out.write(bts)?;
        Ok(())
    }

}

fn condense(steps: &Vec<[Flat; 2]>, inp: u64, ins: u16, mut state: u16) -> Flat {
    let mut flat = Flat{
        out: 0,
        os: 0,
        next: 0
    };
    for i in 0..ins {
        let bit = ((inp >> i) & 1) as usize;
        let step = steps[state as usize][bit];
        flat.out |= step.out << flat.os;
        flat.os += step.os;
        state = step.next;
    }
    flat.next = state;
    flat
}

impl Node {
    fn parse(inp: &mut BitReader) -> Result<Self> {
        let b = inp.read(1)?;
        if b == 0 {
            let c = inp.read(8)? as u8;
            eprintln!("{c:b}");
            Ok(Node::Leaf(c))
        } else {
            let left = Self::parse(inp)?;
            let right = Self::parse(inp)?;
            Ok(Node::INode(Box::new(left), Box::new(right)))
        }
    }

    fn read(&self, inp: &mut BitReader) -> Result<u8> {
        match self {
            Node::Leaf(c) => Ok(*c),
            Node::INode(left, right) => {
                let bit = inp.read(1)?;
                if bit == 0 {
                    left.read(inp)
                } else {
                    right.read(inp)
                }
            }
        }

    }

    fn write_to(&self, out: &mut BitWriter) -> Result<()> {
        match self {
            Node::Leaf(c) => {
                out.write(0, 1)?;
                eprintln!("{c:b}");
                out.write(*c as u64, 8)?;
            }
            Node::INode(a, b) => {
                out.write(1, 1)?;
                a.write_to(out)?;
                b.write_to(out)?;
            }
        }
        Ok(())
    }

    fn mkconv(&self, conv: &mut [(u64, u32); 256], prefix: u64, used: u32) {
        match self {
            Node::Leaf(c) => {
                conv[*c as usize] = (prefix, used)
            }
            Node::INode(a, b) => {
                a.mkconv(conv, prefix              , used + 1);
                b.mkconv(conv, prefix | (1 << used), used + 1);
            }
        }
    }
    fn flat(&self, out: &mut Vec<[Flat; 2]>) -> Flat {
        match self {
            Node::Leaf(c) => {
                Flat{
                    out: *c as u64,
                    os: 8,
                    next: 0,
                }
            }
            Node::INode(a, b) => {
                let i = out.len();
                out.push([Flat::default() ;2]);
                out[i] = [a.flat(out), b.flat(out)];
                Flat{
                    out: 0,
                    os: 0,
                    next: i as u16
                }
            }
        }
    }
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


pub fn encode(inp: &mut dyn Read, out: &mut dyn Write) -> Result<()> {

    let mut fl = vec![];
    inp.read_to_end(&mut fl)?;
    let mut counts: [u32; 256] = [0; 256];
    for &c in &fl {
        counts[c as usize] += 1;
    }
    let mut hp = BinaryHeap::<PrefixTree>::new();
    for c in 0..256 {
        if counts[c] > 0 {
            hp.push(PrefixTree{weight: counts[c], node: Box::new(Node::Leaf(c as u8))});
        }
    }

    while hp.len() >= 2 {
        let t1 = hp.pop().ok_or("unreachable")?;
        let t2 = hp.pop().ok_or("unreachable")?;
        hp.push(PrefixTree{
            weight: t1.weight + t2.weight,
            node: Box::new(Node::INode(t1.node, t2.node))
        })
    }

    if hp.len() == 0 {
        hp.push(PrefixTree{weight: 0, node: Box::new(Node::Leaf(0))});
    }

    let pt = hp.pop().unwrap();

    eprintln!("{:?}", pt);

    let mut buf_writer = BufWriter::new(out);
    let mut bw = BitWriter::new(&mut buf_writer);

    bw.write(u64::from_le_bytes(*b"HVC HUFF"), 64)?;

    pt.node.write_to(&mut bw)?;

    bw.write(fl.len() as u64, 64)?;

    let mut conv: [(u64, u32); 256] = [(0, 0); 256];

    pt.node.mkconv(&mut conv, 0, 0);

    for &c in &fl {
        let (ba, sz) = conv[c as usize];
        //eprintln!("printed: {}", c as char);
        //eprintln!("enc: {:b}", ba);
        //eprintln!("sz: {}", sz);
        bw.write(ba, sz)?;
    }

    bw.flush()?;

    Ok(())
}

pub fn decode_slow(inp: &mut dyn Read, out: &mut dyn Write) -> Result<()> {


    let mut buf_reader = BufReader::new(inp);
    let mut br = BitReader::new(&mut buf_reader);

    let mut bw = BufWriter::new(out);

    let sig = br.read(64)?;
    assert!(sig.to_le_bytes() == *b"HVC HUFF");

    let pt = Node::parse(&mut br)?;
    eprintln!("{pt:?}");

    let chs = br.read(64)?;

    for _ in 0..chs {
        let c = pt.read(&mut br)?;
        bw.write_all(&[c])?;
    }

    bw.flush()?;

    Ok(())
}

pub fn decode_flat(inp: &mut dyn Read, out: &mut dyn Write) -> Result<()> {


    let mut buf_reader = BufReader::new(inp);
    let mut br = BitReader::new(&mut buf_reader);

    let mut bw = BufWriter::new(out);

    let sig = br.read(64)?;
    assert!(sig.to_le_bytes() == *b"HVC HUFF");

    let pt = Node::parse(&mut br)?;
    eprintln!("{pt:?}");

    let chs = br.read(64)?;

    let mut flat = vec![];
    pt.flat(&mut flat);

    let mut state = 0;
    let mut index = 0u64;
    while index < chs {
        let bit = br.read(1)?;
        let tr = flat[state][bit as usize];
        index += (tr.os / 8) as u64;
        tr.write(&mut bw)?;
        state = tr.next as usize;
    }

    bw.flush()?;

    Ok(())
}

pub fn decode<const N: u8>(inp: &mut dyn Read, out: &mut dyn Write) -> Result<()>
    where [(); 1usize << N]: {


    let mut buf_reader = BufReader::new(inp);
    let mut br = BitReader::new(&mut buf_reader);

    let mut bw = BufWriter::new(out);

    let sig = br.read(64)?;
    assert!(sig.to_le_bytes() == *b"HVC HUFF");

    let pt = Node::parse(&mut br)?;
    eprintln!("{pt:?}");

    let chs = br.read(64)?;

    let mut flat = vec![];
    pt.flat(&mut flat);

    let table: Vec<[Flat; 1usize << N]> = (0..flat.len()).map(|i| {
        array::from_fn(|j| {
            condense(&flat, j as u64, N as u16, i as u16)
        })
    }).collect();

    eprintln!("precomputation done");

    let mut state = 0;
    let mut index = 0u64;
    while index < chs - (N as u64) {
        let byte = br.read(N as u32)?;
        let tr = table[state][byte as usize];
        index += (tr.os / 8) as u64;
        tr.write(&mut bw)?;
        state = tr.next as usize;
    }

    while index < chs {
        let bit = br.read(1)?;
        let tr = flat[state][bit as usize];
        index += (tr.os / 8) as u64;
        tr.write(&mut bw)?;
        state = tr.next as usize;
    }

    bw.flush()?;

    Ok(())
}
