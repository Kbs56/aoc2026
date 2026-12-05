use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Result},
};

fn main() -> Result<()> {
    let file = File::open("src/input.txt")?;
    calculate(file)
}

fn calculate(file: File) -> Result<()> {
    let reader = BufReader::new(file);
    let mut counts = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let num: i32 = line.parse().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut ranked_counts: Vec<_> = counts.into_iter().collect();
    ranked_counts.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));

    let top_numbers: Vec<_> = ranked_counts
        .iter()
        .take(3)
        .map(|&(number, _)| number)
        .collect();

    let bottom_numbers: Vec<_> = ranked_counts
        .iter()
        .rev()
        .take(3)
        .map(|&(number, _)| number)
        .collect();

    let top_result: i32 = top_numbers.iter().product();
    let bottom_result: i32 = bottom_numbers.iter().product();

    println!("{top_result}");
    println!("{bottom_result}");

    Ok(())
}
