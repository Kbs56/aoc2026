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
        .into_iter()
        .take(3)
        .map(|(number, _)| number)
        .collect();

    let result: i32 = top_numbers.iter().product();

    println!("{result}");

    Ok(())
}
