use std::{
    collections::{
        HashMap, HashSet, VecDeque,
        hash_map::{self, *},
    },
    fmt::format,
    fs::File,
    io::{BufRead, BufReader},
    ops::Not,
};

use crate::solution::Solution;

pub struct Day3 {
    pub input_path: &'static str,
}

const TREE: char = '#';
const GROUND: char = '.';

impl Day3 {
    pub fn make_key(&self, coords: (usize, usize), size: usize) -> String {
        let (x, y) = coords;

        let mut variations = vec![(x, y), (x + size, y), (x, y + size), (x + size, y + size)];

        variations.sort();

        let mut output = String::new();

        for (x, y) in variations {
            output.push_str(&format!("({}-{})", x, y));
            output.push('-');
        }

        output
    }
}

impl Solution<i32> for Day3 {
    fn run(&self) -> Result<i32, String> {
        let input = File::open(&self.input_path)
            .map_err(|_| "Failed to find input file for day1".to_owned())?;

        let reader = BufReader::new(input);

        let mut squares_count = 0;

        let mut work_queue = VecDeque::new();

        let mut grid = HashMap::new();

        let mut num_rows = 0;
        let mut num_columns = 0;

        for (y, line) in reader.lines().enumerate() {
            let line = line.map_err(|_| "Failed to read input file line for day3")?;

            if y == 0 {
                num_columns = line.len();
            }

            for (x, ch) in line.chars().enumerate() {
                if ch == TREE {
                    work_queue.push_back((x, y));

                    grid.entry(x).or_insert(vec![]).push(y);
                }
            }

            num_rows += 1;
        }

        println!("square_size={}x{}", num_rows, num_columns);

        // println!("grid={:#?}", grid);

        let mut visited = HashSet::new();

        println!("work={:?}", work_queue);

        while let Some((row, col)) = work_queue.pop_front() {
            // Process current cell

            println!("processing={:?}", (row, col));

            let row_limit = (num_rows - 1) - row;
            let col_limit = (num_columns - 1) - col;
            let max_offset = row_limit.min(col_limit);

            for size in 1..=max_offset {
                let key = self.make_key((row, col), size);

                // println!("key={key}");

                if visited.contains(&key) {
                    continue;
                }

                let variations = vec![
                    (row, col),
                    (row + size, col),
                    (row, col + size),
                    (row + size, col + size),
                ];

                println!("variations={:?}", variations);

                if variations.iter().all(|(x, y): &(usize, usize)| {
                    grid.get(x).is_some() && grid.get(x).unwrap().contains(y)
                }) {
                    squares_count += 1;
                }

                visited.insert(key);
            }
        }

        println!("work_queue = ${:?}", work_queue);

        println!("squares_count={squares_count}");

        return Ok(squares_count);
    }
}
