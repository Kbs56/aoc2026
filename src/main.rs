mod day01;
mod day02;
mod day03;

use std::{env, fs::File, io};

pub(crate) enum Part {
    One,
    Two,
}

fn main() -> io::Result<()> {
    const USAGE: &str = "Usage: cargo run -- <day> [--part <1|2>] [--test]";

    let mut args = env::args().skip(1);
    let day_arg = args.next().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Missing day argument. {USAGE}"),
        )
    })?;
    let day = day_arg
        .parse::<u8>()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;

    let mut part = None;
    let mut use_test_input = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--test" if !use_test_input => use_test_input = true,
            "--part" if part.is_none() => {
                part = match args.next().as_deref() {
                    Some("1") => Some(Part::One),
                    Some("2") => Some(Part::Two),
                    _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
                };
            }
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
        }
    }

    let run: fn(File, Option<Part>) -> io::Result<()> = match day {
        1 => day01::run,
        2 => day02::run,
        3 => day03::run,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Day {day} is not implemented"),
            ));
        }
    };

    let input_name = if use_test_input {
        "test-input.txt"
    } else {
        "input.txt"
    };
    let input = File::open(format!("src/day{day:02}/{input_name}"))?;
    run(input, part)
}
