mod day01;
mod day02;

use std::{env, fs::File, io};

fn main() -> io::Result<()> {
    const USAGE: &str = "Usage: cargo run -- <day> [--test]";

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

    let input_name = match args.next().as_deref() {
        None => "input.txt",
        Some("--test") if args.next().is_none() => "test-input.txt",
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    };

    let run: fn(File) -> io::Result<()> = match day {
        1 => day01::run,
        2 => day02::run,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Day {day} is not implemented"),
            ));
        }
    };

    let input = File::open(format!("src/day{day:02}/{input_name}"))?;
    run(input)
}
