use std::{
    collections::HashSet,
    fs::File,
    io::{Error, ErrorKind, Read, Result},
};

use crate::Part;

#[derive(PartialEq, Eq)]
enum Cell {
    Filled,
    Empty,
}

fn part1(grid: &[Vec<Cell>]) -> i32 {
    let mut count = 0;

    for (top, top_row) in grid.iter().enumerate() {
        for (left, cell) in top_row.iter().enumerate() {
            if cell != &Cell::Filled {
                continue;
            }

            for (bottom, bottom_row) in grid.iter().enumerate().skip(top + 1) {
                let right = left + (bottom - top);

                if top_row.get(right) == Some(&Cell::Filled)
                    && bottom_row.get(left) == Some(&Cell::Filled)
                    && bottom_row.get(right) == Some(&Cell::Filled)
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(grid: &[Vec<Cell>]) -> i32 {
    let mut corners = Vec::new();
    for (row, cells) in grid.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            if cell == &Cell::Filled {
                corners.push((row as isize, col as isize));
            }
        }
    }

    let filled: HashSet<_> = corners.iter().copied().collect();

    let mut count = 0;
    for (index, &(row, col)) in corners.iter().enumerate() {
        let start = (row, col);
        for &(end_row, end_col) in &corners[index + 1..] {
            let side_rows = end_row - row;
            let side_cols = end_col - col;
            let (turn_rows, turn_cols) = (side_cols, -side_rows);

            let third_corner = (end_row + turn_rows, end_col + turn_cols);
            let fourth_corner = (row + turn_rows, col + turn_cols);

            // Skip if another corner comes before the start in row-major order.
            if third_corner < start || fourth_corner < start {
                continue;
            }

            if filled.contains(&third_corner) && filled.contains(&fourth_corner) {
                count += 1;
            }
        }
    }
    count
}

fn load_grid(mut file: File) -> Result<Vec<Vec<Cell>>> {
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut grid = Vec::new();
    for (row_index, line) in contents.lines().enumerate() {
        let mut row = Vec::new();
        for (column_index, character) in line.chars().enumerate() {
            let cell = match character {
                '#' => Cell::Filled,
                '.' => Cell::Empty,
                _ => {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!(
                            "Unexpected grid character {character:?} at row {}, column {}",
                            row_index + 1,
                            column_index + 1
                        ),
                    ));
                }
            };
            row.push(cell);
        }
        grid.push(row);
    }

    Ok(grid)
}

pub fn run(file: File, part: Option<Part>) -> Result<()> {
    let grid = load_grid(file)?;
    let result = match part {
        Some(Part::One) => part1(&grid),
        Some(Part::Two) | None => part2(&grid),
    };
    println!("{result}");
    Ok(())
}
