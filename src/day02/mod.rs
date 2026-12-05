use std::{
    fs::File,
    io::{Read, Result},
};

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

pub fn run(file: File) -> Result<()> {
    let instructions = read_instructions(file)?;

    let mut current_color = Color::Red;
    let mut distance_traveled = 0;

    for ch in instructions.chars() {
        if let Some(color) = color_from_char(ch) {
            distance_traveled += current_color.distance_to(color);
            current_color = color;
        }
    }

    println!("{distance_traveled}");
    Ok(())
}
