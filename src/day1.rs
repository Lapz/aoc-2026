use std::{
    cmp::Ordering,
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

use crate::solution::Solution;

pub struct Day1;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Entry {
    key: i32,
    freq: i32,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.freq.cmp(&self.freq).reverse() // switch if you want a max heap
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const K: usize = 3;

impl Solution for Day1 {
    fn run() -> Result<(), String> {
        let maybe_file = File::open("data/day1.txt");

        if let Err(_) = maybe_file {
            return Err("Failed to find input file for day1".into());
        }

        let file = maybe_file.unwrap();

        let reader = BufReader::new(file);

        let mut freq: HashMap<i32, i32> = HashMap::new();

        for line in reader.lines() {
            if let Ok(line) = line {
                let line_as_num = line.parse::<i32>().expect("Unable to parse line to number");

                freq.entry(line_as_num)
                    .and_modify(|counter| *counter += 1)
                    .or_insert(1);
            }
        }

        let mut heap = std::collections::BinaryHeap::with_capacity(freq.len());

        for (key, freq) in freq.iter() {
            heap.push(Entry {
                key: *key,
                freq: *freq,
            });

            if heap.len() > K {
                heap.pop();
            }
        }

        let mut result = 1;

        for entry in &heap {
            result *= entry.key
        }

        println!("result {:#?}", result);

        return Ok(());
    }
}
