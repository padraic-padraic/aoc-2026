mod days;

use clap::Parser;
use crate::days::AoC;

fn main() -> Result<(), String>{
    let aoc_args = AoC::parse();
    aoc_args.dispatch_to_day()?;
    Ok(())
}
