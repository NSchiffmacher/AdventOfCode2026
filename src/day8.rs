use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;
use num::integer::Roots;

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
            step += 1;
        }
        current[(self.start-1)..(self.start+self.length-1)].to_string()
    }

    pub fn length_at_step(&self, step: i64) -> i64 {
        self.seed.len() as i64 + step * (step - 1) / 2
    }

    pub fn find_step(&self, position: i64) -> i64 {
        // We have L0 + (k-1)(k-2)/2 < position <= L0 + k(k-1)/2
        // Quadratic formula, that we can solve to get
        // step = ceil((-1+sqrt(1+8(position-L0)))  / 2)
        let n = (position - self.seed.len() as i64) as f64;
        (((1.0 + 8.0 * n).sqrt() - 1.0) / 2.0).ceil() as i64
    }

    pub fn find_char_for(&self, position: i64) -> &str {
        if position <= self.seed.len() as i64 {
            let k = position as usize - 1;
            return &self.seed[k..(k+1)];
        }

        // At step n, the letter at offset k comes from position 2N-k
        // So we can find the step that generates position 2N-k and start again ? 
        // What about the fact that the password is 16 chars ?
        // Well... we might just do it for each letter, one after the other ? 
        // Might be the simplest way
        let step = self.find_step(position);
        let offset = position - self.length_at_step(step);
        return self.find_char_for(2 * step - offset);
    }

    fn part2(&mut self) -> String {
        let mut result = String::new();
        let start = self.start as i64 + 100_000_000_000_000;
        for target in start..(start + self.length as i64) {
            result.push_str(self.find_char_for(target));
        }
        result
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