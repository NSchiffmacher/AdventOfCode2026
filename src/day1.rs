use std::collections::{BTreeMap, HashMap};
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    occurences: HashMap<u32, i32>,
}

impl Solution {
    pub fn init() -> Self {
        let mut occurences = HashMap::new();
        for line in read_to_string("inputs/day1.txt").unwrap().lines() {
            let id = line.parse().unwrap();
            occurences.entry(id).and_modify(|occ| { *occ += 1 }).or_insert(1);
        }

        Self {
            occurences
        }
    }

    fn part1(&mut self) -> u32 {
        self.occurences.iter().sorted_by_key(|(_k, v)| -**v).take(3).map(|(k, _v)| *k).product::<u32>()
    }

    fn part2(&mut self) -> u32 {
        self.occurences.iter().sorted_by_key(|(_k, v)| **v).take(3).map(|(k, _v)| *k).product::<u32>()
    }

    pub fn solve(&mut self) {
        println!("========= DAY 1 ========");
        print!("Solving part 1: ");
        io::stdout().flush().unwrap();

        let start = std::time::Instant::now();
        let part1 = self.part1();
        let part1_time = start.elapsed();
        println!("{:?} (took {:?})", part1, part1_time);

        print!("Solving part 2: ");
        io::stdout().flush().unwrap();
        let start = std::time::Instant::now();
        let part2 = self.part2();
        let part2_time = start.elapsed();
        println!("{:?} (took {:?})", part2, part2_time);
        println!();
    }
}