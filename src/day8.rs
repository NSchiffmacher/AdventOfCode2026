use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    seed: String,
    start: usize, 
    length: usize
}

impl Solution {
    pub fn init() -> Self {
        let mut lines = Vec::new();
        for line in read_to_string("inputs/day8.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        Self {
            seed: lines[0].strip_prefix("Seed: ").unwrap().to_string(),
            start: lines[1].strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap(),
            length: lines[2].strip_prefix("Password length: ").unwrap().parse::<usize>().unwrap(),
        }
    }

    pub fn naive_step(current: &mut String, n: usize) {
        let slice = current[(n-1)..(2*n-1)].to_string();
        current.extend(slice.chars().rev());
    }

    fn part1(&mut self) -> String {
        let mut step = 1;
        let mut current = self.seed.clone();
        while current.len() < self.start + self.length {
            Self::naive_step(&mut current, step);
            // println!("Step {step}: {current}");
            step += 1;
        }
        current[(self.start-1)..(self.start+self.length-1)].to_string()
    }

    fn part2(&mut self) -> String {
        let start = self.start + 100000000000000;
        let mut step = 1;
        let mut current = self.seed.clone();
        while current.len() < start + self.length {
            Self::naive_step(&mut current, step);
            // println!("Step {step}: {current}");
            step += 1;
        }
        current[(start-1)..(start+self.length-1)].to_string()
    }

    pub fn solve(&mut self) {
        println!("========= DAY 8 ========");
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