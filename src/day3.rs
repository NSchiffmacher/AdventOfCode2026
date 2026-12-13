use std::cmp::min;
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::io::{self, Write};
use std::ops::Add;

#[allow(unused_imports)]
use itertools::Itertools;

type Coord = (isize, isize);

pub struct Solution {
    map: HashSet<Coord>,
    size: Coord,
}

impl Solution {
    pub fn init() -> Self {
        let mut map = HashSet::new();
        let mut size = (0, 0);
        for (y, line) in read_to_string("inputs/day3.txt").unwrap().lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                match c {
                    '.' => (),
                    '#' => { map.insert((x as isize, y as isize)); },
                    _ => panic!("Invalid character")
                }
                size.0 = x as isize + 1;
            }
            size.1 = y as isize + 1;
        }

        Self {
            map,
            size
        }
    }

    fn part1(&mut self) -> usize {
        let mut squares = 0;
        for y in 0..self.size.1 {
            for x in 0..self.size.0 { 
                for w in 1..=min(self.size.1 - y, self.size.0 - x) {
                    if Self::check(&self.map, (x, y), w) {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }

    fn check(map: &HashSet<Coord>, position: Coord, offset: isize) -> bool {
        map.contains(&position) && map.contains(&(position.0, position.1 + offset)) && map.contains(&(position.0 + offset, position.1)) && map.contains(&(position.0 + offset, position.1 + offset))
    }

    fn part2(&mut self) -> usize {
        let mut res = 0;
        let values: Vec<Coord> = self.map.iter().cloned().collect();
        for pair in values.iter().combinations(2) {
            let (x1, y1) = *pair[0];
            let (x2, y2) = *pair[1];

            let dx = x2 - x1; 
            let dy = y2 - y1; 

            for rot in [(-dy, dx), (dy, -dx)] {
                let point_c = (x1 + rot.0, y1 + rot.1);
                let point_d = (x2 + rot.0, y2 + rot.1);

                if self.map.contains(&point_c) && self.map.contains(&point_d) {
                    res += 1;
                }
            }
        }

        res / 4
    }

    fn print_map(map: &HashSet<Coord>, size: &Coord) {
        let mut result = String::new();
        for y in 0..size.1 {
            result.push('\n');
            for x in 0..size.0 {
                let c = if map.contains(&(x, y)) { '#' } else { '.' };
                result.push(c);
            }
        }
        println!("{}", result);
    }

    pub fn solve(&mut self) {
        println!("========= DAY 3 ========");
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