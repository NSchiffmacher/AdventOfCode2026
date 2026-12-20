use std::fs::read_to_string;
use std::io::{self, Write};
use std::thread::current;

#[allow(unused_imports)]
use itertools::Itertools;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[repr(u32)]
enum BarcodeElement {
    RED = 0,
    ORANGE = 1,
    YELLOW = 2,
    GREEN = 3,
    BLUE = 4,
    VIOLET = 5 
}

impl TryFrom<char> for BarcodeElement {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use crate::day4::BarcodeElement::*;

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
    lines: Vec<String>,
}

impl Solution {
    pub fn init() -> Self {
        let mut lines = Vec::new();
        for line in read_to_string("inputs/day4.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        Self {
            lines,
        }
    }

    pub fn can_print(instructions: &str, target: &str) -> bool {
        if instructions.is_empty() {
            return false;
        }

        // instructions won't have '?', but target will. Any ? in target is OK in printed
        std::iter::zip(instructions.chars().cycle(), target.chars())
            .all(|(p, t)| {
                t == p || t == '?'
            })
    }

    fn part1(&mut self) -> usize{
        let mut result = 0;
        for line in &self.lines {
            result += Self::find_pattern_length(line).expect("All barcodes should be solvable");
        }
        result
    }

    fn part2(&mut self) -> usize {
        let mut complete_barcode = self.lines.join("");
        Self::find_pattern_length(&complete_barcode).expect("All barcodes should be solvable")
    }

    pub fn find_pattern_length(target: &str) -> Option<usize> {
        for pattern_size in 1..=target.len() {
            if Self::find_pattern_length_impl(pattern_size, target) {
                return Some(pattern_size);
            }
        }
        None
    }
    
    fn find_pattern_length_impl(pattern_size: usize, target: &str) -> bool {
        let chars = target.chars().collect::<Vec<_>>();
        let mut pattern = chars.iter().take(pattern_size).cloned().collect::<Vec<_>>();
        chars
            .iter()
            .enumerate()
            .all(|(i, &c)| {
                let pattern_char = pattern[i % pattern_size];
                match pattern_char {
                    '?' if c == '?' => true,
                    '?' if c != '?' => {
                        pattern[i % pattern_size] = c;
                        true
                    },
                    _ => c == '?' || c == pattern_char
                }
            })
    }

    

    pub fn solve(&mut self) {
        println!("========= DAY 4 ========");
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
    fn test_can_print() {
        assert_eq!(Solution::can_print("abc", "abc"), true);
        assert_eq!(Solution::can_print("abc", "abcabc"), true);

        assert_eq!(Solution::can_print("abc", "abc"), true);
        assert_eq!(Solution::can_print("abc", "abcabc"), true);
        assert_eq!(Solution::can_print("abc", "abcabcabc"), true);
        assert_eq!(Solution::can_print("abc", "abcab"), true);
        assert_eq!(Solution::can_print("abc", "abcd"), false);
        assert_eq!(Solution::can_print("abc", "ab"), true);
        assert_eq!(Solution::can_print("abc", "a?c"), true);
        assert_eq!(Solution::can_print("abc", "?bcabc"), true);
        assert_eq!(Solution::can_print("abc", "???"), true);
    }

    #[test]
    fn test_find_pattern_length() {
        assert_eq!(Solution::find_pattern_length("o??v???y"), Some(5));
        assert_eq!(Solution::find_pattern_length("??bg?v??"), Some(4));
        assert_eq!(Solution::find_pattern_length("??b?????"), Some(1));
        assert_eq!(Solution::find_pattern_length("???"), Some(1));
    }
}