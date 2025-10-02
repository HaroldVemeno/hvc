#![feature(generic_const_exprs)]

use clap::*;
use clio::{Input, Output};

mod bit_writer;
mod bit_reader;
mod util;
use util::*;
mod huff;

#[derive(Debug, Parser)]
struct Args {
    #[arg(index = 1, value_enum)]
    command: Commands,

    #[arg(index = 2, value_parser, default_value="-")]
    file: Input,

    #[arg(short, long, value_parser, default_value="-")]
    output: Output,

    #[arg(short, long, action)]
    verbose: bool

}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Commands {
    Encode,
    DecodeSlow,
    DecodeFlat,
    Decode,
    Decode2,
}
use Commands::*;


fn main() -> Result<()> {
    let mut args = Args::parse();
    eprintln!("{:?}", args);
    match args.command {
        Encode => huff::encode(&mut args.file, &mut args.output)?,
        DecodeSlow => huff::decode_slow(&mut args.file, &mut args.output)?,
        DecodeFlat => huff::decode_flat(&mut args.file, &mut args.output)?,
        Decode => huff::decode::<8>(&mut args.file, &mut args.output)?,
        Decode2 => huff::decode::<16>(&mut args.file, &mut args.output)?,
    }

    Ok(())
}
