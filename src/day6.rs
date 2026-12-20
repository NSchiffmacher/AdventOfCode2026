use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub type Id = usize;
pub struct Solution {
    wires: HashMap<Id, Vec<Id>>,
}

impl Solution {
    pub fn init() -> Self {
        let mut wires = HashMap::new();
        for line in read_to_string("inputs/day6.txt").unwrap().lines() {
            let (origin, dests) = line.split_once("-").unwrap();
            let origin = origin.parse::<Id>().unwrap();
            let dests = dests.split(",").map(|s| s.parse::<Id>().unwrap()).collect::<Vec<_>>();

            for dest in dests {
                wires.entry(origin).or_insert_with(Vec::new).push(dest);
                wires.entry(dest).or_insert_with(Vec::new).push(origin);
            }
        }

        Self {
            wires,
        }
    }

    fn part1(&mut self) -> Id {
        let mut remaining = self.wires.keys().copied().collect::<HashSet<_>>();
        while remaining.len() > 1 {
            let new_remaining = remaining
                .iter()
                .copied()
                .filter(|r| {
                    self.wires
                        .get(r)
                        .unwrap()
                        .iter()
                        .filter(|&&d| remaining.contains(&d))
                        .count() == 4
                })
                .collect();
            remaining = new_remaining;
        }

        *remaining.iter().next().unwrap()
    }

    fn part2(&mut self) {

    }

    pub fn solve(&mut self) {
        println!("========= DAY 6 ========");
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