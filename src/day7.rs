use std::collections::HashMap;
use std::fs::read_to_string;
use std::io::{self, Write};
use std::str::FromStr;
use regex::regex;

#[allow(unused_imports)]
use itertools::Itertools;

use crate::day7::Location::Absolute;

pub type T = isize;
pub type Coord = (T, T);
pub type Label = String;

#[derive(Debug, Clone)]
pub enum Location {
    Absolute(Coord),
    Relative(Label, Coord),
    Between(Label, Label),
}

pub struct NamedLocation {
    pub label: Label,
    pub location: Location,
}

impl FromStr for NamedLocation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(capture) = regex!(r"([a-zA-Z]+) is at (\d+),(\d+)").captures(s) {
            return Ok(NamedLocation {
                label: capture[1].to_string(),
                location: Location::Absolute((capture[2].parse::<T>().unwrap(), capture[3].parse::<T>().unwrap()))
            });
        }
        
        if let Some(capture) = regex!(r"([a-zA-Z]+) is ([+-]\d+),([+-]\d+) from ([a-zA-Z]+)").captures(s) {
            return Ok(NamedLocation {
                label: capture[1].to_string(),
                location: Location::Relative(capture[4].to_string(), (capture[2].parse::<T>().unwrap(), capture[3].parse::<T>().unwrap()))
            });
        }

        if let Some(capture) = regex!(r"([a-zA-Z]+) is between ([a-zA-Z]+) and ([a-zA-Z]+)").captures(s) {
            return Ok(NamedLocation {
                label: capture[1].to_string(),
                location: Location::Between(capture[2].to_string(), capture[3].to_string())
            });
        }

        Err("Invalid location".into())
    }
}

#[derive(Debug)]
pub struct Map {
    locations: HashMap<Label, Location>,
}

impl Map {
    pub fn new() -> Self {
        Self {
            locations: HashMap::new()
        }
    }

    pub fn add(&mut self, location: NamedLocation) {
        self.locations.insert(location.label, location.location);
    }
    
    pub fn resolve(&mut self, label: &Label) -> Result<Coord, String> {
        let location = self.locations.get(label).cloned().ok_or(format!("No location found for label {}", label))?;
        let resolved_coords = match location {
            Location::Absolute(coord) => coord,
            Location::Relative(other, offset) => {
                let other = self.resolve(&other)?;
                (other.0 + offset.0, other.1 + offset.1)
            },
            Location::Between(a, b) => {
                let (ax, ay) = self.resolve(&a)?;
                let (bx, by) = self.resolve(&b)?;
                ((ax + bx) / 2, (ay + by) / 2)
            }
        };

        // Updated the cached location
        self.locations.insert(label.into(), Location::Absolute(resolved_coords));
        Ok(resolved_coords)
    }
}

pub struct Solution {
    map: Map
}

impl Solution {
    pub fn init() -> Self {
        let mut map = Map::new();
        for line in read_to_string("inputs/day7.txt").unwrap().lines() {
            let named_location = line.parse::<NamedLocation>().unwrap();
            map.add(named_location);
        }

        Self {
            map
        }
    }

    fn part1(&mut self) -> String {
        let shovel = self.map.resolve(&"SHOVEL".to_string()).unwrap();
        format!("{},{}", shovel.0, shovel.1)
    }

    fn part2(&mut self) {

    }

    pub fn solve(&mut self) {
        println!("========= DAY 7 ========");
        print!("Solving part 1: ");
        io::stdout().flush().unwrap();

        let start = std::time::Instant::now();
        let part1 = self.part1();
        let part1_time = start.elapsed();
        println!("{} (took {:?})", part1, part1_time);

        print!("Solving part 2: ");
        io::stdout().flush().unwrap();
        let start = std::time::Instant::now();
        let part2 = self.part2();
        let part2_time = start.elapsed();
        println!("{:?} (took {:?})", part2, part2_time);
        println!();
    }
}