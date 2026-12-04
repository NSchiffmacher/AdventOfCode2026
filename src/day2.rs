use std::collections::HashMap;
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[repr(u32)]
enum Waypoint {
    RED = 0,
    ORANGE = 1,
    YELLOW = 2,
    GREEN = 3,
    BLUE = 4,
    VIOLET = 5 
}

impl Waypoint {
    const COUNT: i32 = 6;

    pub fn forward_distance(&self, other: &Waypoint) -> i32 {
        if self == other { return Self::COUNT };
        return ((*other as i32) - (*self as i32)).rem_euclid(Self::COUNT);
    }

    pub fn before(&self) -> Self {
        match self {
            Self::RED => Self::VIOLET,
            Self::ORANGE => Self::RED,
            Self::YELLOW => Self::ORANGE,
            Self::GREEN => Self::YELLOW,
            Self::BLUE => Self::GREEN,
            Self::VIOLET => Self::BLUE,
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use crate::day2::Waypoint::*;

        match value {
            'r' => Ok(RED),
            'o' => Ok(ORANGE),
            'y' => Ok(YELLOW),
            'g' => Ok(GREEN),
            'b' => Ok(BLUE),
            'v' => Ok(VIOLET),
            _ => Err("Invalid".into())
        }
    }
}

pub struct Solution {
    program: Vec<Waypoint>,
}

impl Solution {
    pub fn init() -> Self {
        let program = read_to_string("inputs/day2.txt").unwrap()
            .lines()
            .next().unwrap()
            .chars().map(|c| Waypoint::try_from(c).unwrap())
            .collect();

        Self {
            program
        }
    }

    fn part1(&mut self) -> i32 {
        let mut distance = 0;
        let mut current = Waypoint::RED;

        for target in &self.program {
            distance += current.forward_distance(target);
            current = *target;
        }

        distance
    }

    fn part2(&mut self) -> i32 {
        let mut program_occurences = HashMap::new();
        for waypoint in &self.program {
            program_occurences.entry(*waypoint).and_modify(|occ| { *occ += 1; }).or_insert(1);
        }

        let mut current = Waypoint::RED;
        let mut distance = 0;

        while !program_occurences.is_empty() {
            let next = Self::find_next(current,&program_occurences);
            distance += current.forward_distance(&next);

            if let Some(occ) = program_occurences.get_mut(&next) {
                *occ -= 1;
                if *occ == 0 {
                    program_occurences.remove(&next);
                }
            }

            current = next;
        }

        distance
    }

    fn find_next(current: Waypoint, possibilities: &HashMap<Waypoint, i32>) -> Waypoint {
        if *possibilities.get(&current).unwrap_or(&0) > 0 {
            return current;
        }
        return Self::find_next(current.before(), &possibilities);
    }

    pub fn solve(&mut self) {
        println!("========= DAY 2 ========");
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