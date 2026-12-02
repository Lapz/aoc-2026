use std::{
    fmt::write,
    fs::File,
    io::{BufRead, BufReader},
};

use crate::solution::Solution;

pub struct Day1_2025;
#[derive(Debug)]
pub enum Direction {
    Left,
    Right,
}

#[derive(Debug)]
pub struct Instruction {
    direction: Direction,
    distance: isize,
}

impl Instruction {
    fn apply(&self, start: isize) -> (isize, bool) {
        let mod_distance = self.distance % 100;

        let result = match self.direction {
            Direction::Left => start - mod_distance,
            Direction::Right => start + mod_distance,
        };

        println!("mod_distance {mod_distance}, r={}", result);
        if result == 100 {
            return (0, true);
        }

        if result > 100 {
            return (result - 100, false);
        }

        if result < 0 {
            return (result + 100, false);
        }

        return (result, false);
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.direction {
            Direction::Left => write!(f, "L{}", self.distance),
            Direction::Right => write!(f, "R{}", self.distance),
        }
    }
}

impl Solution for Day1_2025 {
    fn run(&self) -> Result<(), String> {
        let file =
            File::open("2025/data/day1.test.txt").map_err(|_| "Failed to find input file")?;

        let reader = BufReader::new(file);

        let mut instructions = vec![];

        for line in reader.lines() {
            let Ok(line) = line else {
                continue;
            };

            let mut chars = line.chars();
            let direction = match chars.next().expect("Missing direction") {
                'L' => Direction::Left,
                'R' => Direction::Right,
                _ => {
                    println!("Unable to parse line {:?}", line);
                    continue;
                }
            };

            let number = chars.fold(String::new(), |mut acc, x| {
                acc.push(x);
                acc
            });

            instructions.push(Instruction {
                direction,
                distance: number.parse::<isize>().expect("Couldn't parse a number"),
            });
        }

        let mut start = 50;

        let mut code = 0;

        println!("The dial starts by pointing at 50");
        for instruction in &instructions {
            let (result, carry) = instruction.apply(start);

            // println!("The dial is rotated {instruction} to point at {result}");

            if result == 0 {
                code += 1;
            }
            if carry {
                code += 1;
            }

            if result < 0 || result > 99 {
                println!(
                    "error The dial is rotated {instruction} to point at {result}, prev={start}"
                )
            }

            start = result;
        }

        println!("Code = {}", code);

        Ok(())
    }
}
