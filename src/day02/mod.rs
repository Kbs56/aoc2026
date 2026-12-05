use std::{
    fs::File,
    io::{Read, Result},
};

use crate::Part;

#[derive(Clone, Copy, Debug)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    const WHEEL: [Color; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn distance_to(self, other: Self) -> usize {
        let from = self as usize;
        let to = other as usize;

        if to > from {
            to - from
        } else {
            Self::WHEEL.len() - (from - to)
        }
    }
}

fn color_from_char(ch: char) -> Option<Color> {
    match ch {
        'r' => Some(Color::Red),
        'o' => Some(Color::Orange),
        'y' => Some(Color::Yellow),
        'g' => Some(Color::Green),
        'b' => Some(Color::Blue),
        'v' => Some(Color::Violet),
        _ => None,
    }
}

fn read_instructions(mut file: File) -> Result<String> {
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn sort_instructions(instructions: &str) -> String {
    // assign a value to every char from Red
    // r = 6
    // v = 5
    // b = 4
    // sort from greatest to least
    // return string in sorted order
    // rybryb => rrbbyy
    let mut ranked: Vec<_> = instructions
        .chars()
        .filter_map(|ch| color_from_char(ch).map(|color| (ch, Color::Red.distance_to(color))))
        .collect();

    ranked.sort_by_key(|&(_, distance)| std::cmp::Reverse(distance));
    ranked.into_iter().map(|(ch, _)| ch).collect::<String>()
}

fn distance_traveled(instructions: &str) -> usize {
    let mut current_color = Color::Red;
    let mut distance = 0;

    for ch in instructions.chars() {
        if let Some(color) = color_from_char(ch) {
            distance += current_color.distance_to(color);
            current_color = color;
        }
    }

    distance
}

fn part1(instructions: &str) -> usize {
    distance_traveled(instructions)
}

fn part2(instructions: &str) -> usize {
    distance_traveled(&sort_instructions(instructions))
}

pub fn run(file: File, part: Option<Part>) -> Result<()> {
    let instructions = read_instructions(file)?;
    let distance = match part {
        Some(Part::One) => part1(&instructions),
        Some(Part::Two) | None => part2(&instructions),
    };
    println!("{distance}");
    Ok(())
}
