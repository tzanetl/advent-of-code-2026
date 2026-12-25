use std::{fs, path};

use clap::Parser;

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Day of AOC, defaults to last day implemented.
    #[arg(long, default_value_t = u8::MAX)]
    day: u8,
    /// Run full individual input, defaults to example input.
    #[arg(short, long, default_value_t = false)]
    full: bool,
    /// Process given input, overrides the --full flag.
    #[arg(short, long)]
    input: Option<String>,
}

fn input_for_the_day(day: u8, full: bool) -> String {
    let file_name = if full { "full.txt" } else { "sample.txt" };
    let s = format!("{}/../../inputs/day_{:0>2}/{}", file!(), day, file_name);
    let file_path = path::Path::new(&s);
    fs::read_to_string(file_path).unwrap()
}

fn main() {
    let args = Args::parse();

    let day_function_refs = [
        day_01::run,
        day_02::run,
        day_03::run,
        day_04::run,
        day_05::run,
        day_06::run,
        day_07::run,
        day_08::run,
    ];
    let target =
        day_function_refs.get((args.day - 1) as usize).unwrap_or(day_function_refs.last().unwrap());

    let input = if let Some(cli_input) = args.input {
        cli_input
    } else if args.day as usize > day_function_refs.len() {
        input_for_the_day(day_function_refs.len() as u8, args.full)
    } else {
        input_for_the_day(args.day, args.full)
    };
    let lines: Vec<&str> = input.lines().collect();

    target(&lines);
}
