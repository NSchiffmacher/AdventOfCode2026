use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::io::{self, Write};

use bimap::BiHashMap;
#[allow(unused_imports)]
use itertools::Itertools;

pub type Id = usize;
pub struct Solution {
    wires: HashMap<Id, Vec<Id>>,
    center: Option<Id>,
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
            center: None,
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

        self.center = Some(*remaining.iter().next().unwrap());
        *self.center.as_ref().unwrap()
    }

    fn find_corners(wires: &HashMap<Id, Vec<Id>>) -> Vec<Id> {
        wires
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .collect()
    }

    fn fill_row(starting_corner: Id, (dx, dy): (i32, i32), wires: &HashMap<Id, Vec<Id>>, map: &mut BiHashMap<Id, (i32, i32)>) {
        let mut current = starting_corner;

        loop {
            if let Some(next) = wires[&current].iter().filter(|&id| wires[id].len() <= 3 && !map.contains_left(id)).next() {
                let (x, y) = map.get_by_left(&current).unwrap();
                map.insert(*next, (x + dx, y + dy));
                current = *next;

                if wires[&current].len() == 2 {
                    // Reached the next corner
                    break;
                }
            } else {
                break;
            }
        }
    } 

    pub fn find_transform(targets: &HashMap<Id, (i32, i32)>, map: &BiHashMap<Id, (i32, i32)>) -> Result<impl Fn(&(i32, i32)) -> (i32, i32), ()>{
        let reference = *targets.keys().next().ok_or(())?;
        let reference_pos = *map.get_by_left(&reference).ok_or(())?;
        let reference_pos_target = targets[&reference];

        for (sx, sy, flip) in [(1, 1, false), (1, -1, false), (-1, 1, false), (-1, -1, false), (1, 1, true), (1, -1, true), (-1, 1, true), (-1, -1, true)] {
            let transform = move |p: &(i32, i32)| {
                let (mut x, mut y) = (p.0 - reference_pos.0, p.1 - reference_pos.1);

                if flip {
                    std::mem::swap(&mut x, &mut y);
                }

                (
                    reference_pos_target.0 + sx * x,
                    reference_pos_target.1 + sy * y,
                )
            };

            // Try the transform, and check if it matches all target
            if targets
                .iter()
                .all(|(id, target)| transform(map.get_by_left(id).unwrap()) == *target) {
                    return Ok(transform);
                }
        }

        Err(())
    }

    fn part2(&mut self) -> String {
        let mut map: BiHashMap<Id, (i32, i32)> = BiHashMap::new();
        let corners = Self::find_corners(&self.wires);

        // We will arbitrarily choose one of the corners as the top-left corner and assign it coordinates (0, 0)
        // We will flip / rotate at the very end
        let corner = corners.iter().next().unwrap();
        map.insert(*corner, (0, 0));

        // Fill the top row
        Self::fill_row(*corner, (1, 0), &self.wires, &mut map);

        // Then build each row from there
        let map_size = map.len();
        for y in 0..(map_size-1) {
            for x in 0..map_size {
                let top = *map.get_by_right(&(x as i32, y as i32)).unwrap();
                let bottom = *self
                    .wires[&top]
                    .iter()
                    .filter(|&id| !map.contains_left(id))
                    .exactly_one()
                    .unwrap();

                map.insert(bottom, (x as i32, y as i32 + 1));
            }
        }

        // Find the matching transform
        let mut targets = HashMap::new();
        targets.insert(1, (47,30));
        targets.insert(2, (29,59));
        targets.insert(3, (56,35));
        let transform = Self::find_transform(&targets, &map).expect("A transform must exist");
    
        // Finally, return the coordinates of the light
        let coordinates = transform(map.get_by_left(&2026).unwrap());
        format!("{},{}", coordinates.0, coordinates.1)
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
        println!("{} (took {:?})", part2, part2_time);
        println!();
    }
}