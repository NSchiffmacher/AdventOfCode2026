use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;
use std::io::{self, Write};
use std::str::FromStr;
use regex::regex;

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    buttons: Vec<Instructions>,
}

pub type T = usize;

#[derive(Debug, Clone)]
pub enum Instructions {
    Append(T),
    Multiply(T),
    Divide(T), 
    Replace(char, char),
    Oct,
    Bksp,
}

impl Instructions {
    pub fn apply(&self, input: T) -> T {
        let result = match self {
            Instructions::Append(x) => input * 10 + x,
            Instructions::Multiply(x) => input * x,
            Instructions::Divide(x) => num::Integer::div_floor(&input, x),
            Instructions::Replace(x, y) => input.to_string().replace(*x, &y.to_string()).parse::<T>().unwrap(),
            Instructions::Oct => format!("{:o}", input).parse::<T>().unwrap(),
            Instructions::Bksp => num::Integer::div_floor(&input, &10),
        };
        if result > 9999 { input } else { result }
    }
}

impl FromStr for Instructions {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            return Ok(Instructions::Oct)
        }

        if s == "[bksp]" {
            return Ok(Instructions::Bksp)
        }

        if let Some(capture) = regex!(r"\[(\d+)\]").captures(s) {
            return Ok(Instructions::Append(*&capture[1].parse::<T>().unwrap()))
        }
        
        if let Some(capture) = regex!(r"\[\*(\d+)\]").captures(s) {
            return Ok(Instructions::Multiply(*&capture[1].parse::<T>().unwrap()))
        }
        
        if let Some(capture) = regex!(r"\[\/(\d+)\]").captures(s) {
            return Ok(Instructions::Divide(*&capture[1].parse::<T>().unwrap()))
        }
        
        if let Some(capture) = regex!(r"\[(\w)->(\w)\]").captures(s) {
            return Ok(Instructions::Replace(*&capture[1].parse::<char>().unwrap(), *&capture[2].parse::<char>().unwrap()))
        }

        Err("Invalid instruction".into())
    }
}

impl Solution {
    pub fn init() -> Self {
        let buttons = read_to_string("inputs/day5.txt")
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .split(" ")
            .map(|s| s.parse::<Instructions>().unwrap())
            .collect();

        Self {
            buttons
        }
    }

    fn part1(&mut self) -> T {
        (1..=3)
            .flat_map(|k| {
                std::iter::repeat(self.buttons.iter())
                    .take(k)
                    .multi_cartesian_product()})
            .map(|perm| {
                perm.iter().fold(0, |acc, instr| instr.apply(acc))
            })
            .unique()
            .sum()
    }

    fn part2(&mut self) -> T {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::new(); 
        queue.push_back(0);

        while let Some(value) = queue.pop_front() {
            for instruction in &self.buttons {
                let new_value = instruction.apply(value);
                if !seen.contains(&new_value) {
                    seen.insert(new_value);
                    queue.push_back(new_value);
                }
            }
        }
        seen.iter().sum()
    }

    pub fn solve(&mut self) {
        println!("========= DAY 5 ========");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instructions() {
        let append_three = Instructions::Append(3);
        let multiply_by_9 = Instructions::Multiply(9);
        let divide_by_7 = Instructions::Divide(7);
        let replace_one_with_eight = Instructions::Replace('1', '8');
        let oct = Instructions::Oct;
        let bksp = Instructions::Bksp;

        assert_eq!(append_three.apply(0), 3);
        assert_eq!(append_three.apply(3), 33);
        assert_eq!(Instructions::Append(1).apply(123), 1231);
        assert_eq!(multiply_by_9.apply(0), 0);
        assert_eq!(multiply_by_9.apply(123), 123*9);
        assert_eq!(divide_by_7.apply(118), 16);
        assert_eq!(divide_by_7.apply(16), 2);
        assert_eq!(replace_one_with_eight.apply(101), 808);
        assert_eq!(Instructions::Replace('0', '8').apply(0), 8);
        assert_eq!(oct.apply(123), 173);
        assert_eq!(oct.apply(173), 255);
        assert_eq!(bksp.apply(26), 2);
        assert_eq!(bksp.apply(2), 0);
        assert_eq!(bksp.apply(0), 0);
    }
}