use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Result},
};

use crate::Part;

fn rank_counts(file: File) -> Result<Vec<(i32, usize)>> {
    let reader = BufReader::new(file);
    let mut counts = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let num: i32 = line.parse().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut ranked_counts: Vec<_> = counts.into_iter().collect();
    ranked_counts.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
    Ok(ranked_counts)
}

fn part1(ranked_counts: &[(i32, usize)]) -> i32 {
    ranked_counts
        .iter()
        .take(3)
        .map(|&(number, _)| number)
        .product()
}

fn part2(ranked_counts: &[(i32, usize)]) -> i32 {
    ranked_counts
        .iter()
        .rev()
        .take(3)
        .map(|&(number, _)| number)
        .product()
}

pub fn run(file: File, part: Option<Part>) -> Result<()> {
    let ranked_counts = rank_counts(file)?;
    if matches!(part, Some(Part::One) | None) {
        println!("{}", part1(&ranked_counts));
    }
    if matches!(part, Some(Part::Two) | None) {
        println!("{}", part2(&ranked_counts));
    }

    Ok(())
}
