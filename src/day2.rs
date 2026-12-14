use std::{
    collections::{
        HashMap,
        hash_map::{self, *},
    },
    fs::File,
    io::{BufRead, BufReader},
    ops::Not,
};

use crate::solution::Solution;

pub struct Day2 {
    pub input_path: &'static str,
    pub instructions: String,
}

impl Day2 {
    pub fn rearrange(&mut self) {
        let mut output = String::new();

        let mut freq = HashMap::new();

        for char in self.instructions.chars() {
            freq.entry(char).and_modify(|freq| *freq += 1).or_insert(1);
        }

        for color in vec!['r', 'v', 'b', 'g', 'y', 'o'] {
            if let Some(freq) = freq.get(&color) {
                output.push_str(&color.to_string().repeat(*freq));
            }
        }

        self.instructions = output;
    }
}

impl Solution<i32> for Day2 {
    fn run(&self) -> Result<i32, String> {
        let input = File::open(&self.input_path)
            .map_err(|_| "Failed to find input file for day1".to_owned())?;

        let mut reader = BufReader::new(input);

        let instructions = &self.instructions;

        let mut distance = 0;

        let mut input_str = String::new();

        let _ = reader.read_line(&mut input_str);

        let mut iter = input_str.chars().peekable();

        let _ = iter.next();

        for char in instructions.chars() {
            let mut dist = 0;

            while let Some(x) = iter.by_ref().next() {
                println!("Walked past {x}");

                dist += 1;
                if x == char {
                    break;
                }
            }

            println!("robot travels distance {dist} to next {char} waypoint");

            // iter.take_while(|x| *x != char);

            distance += dist
        }

        println!("instruction={instructions}, distance={distance}");

        return Ok(distance);
    }
}
