use elfcode::prelude::*;

pub struct Day02;

// Infinitely repeating
const WAYPOINTS: &[u8] = b"roygbv";

impl Solution for Day02 {
    type Input<'a> = Vec<i64>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        raw.trim()
            .bytes()
            .map(|b| {
                WAYPOINTS
                    .iter()
                    .position(|&c| c == b)
                    .map(|i| i as i64)
                    .with_context(|| format!("unknown waypoint {:?}", b as char))
            })
            .collect()
    }

    fn part1(program: &Self::Input<'_>) -> Result<impl Answer> {
        let mut current_waypoint: i64 = 0;
        let mut distance_travelled: i64 = 0;
        for waypoint in program {
            // We substract 1 and then add it back after the mod so we get a range of 1-6 instead of 0-5 (e.g. current=b and target=b will count as 6 instead of 0)
            distance_travelled += dbg!((dbg!(waypoint) - dbg!(current_waypoint) - 1).rem_euclid(6) + 1);
            current_waypoint = *waypoint
        }

        Ok(distance_travelled)
    }

    fn part2(program: &Self::Input<'_>) -> Result<impl Answer> {
        let mut counts = [0usize; 6];
        for &waypoint in program {
            counts[waypoint as usize] += 1;
        }

        let mut current_waypoint: i64 = 0;
        let mut distance_travelled: i64 = 0;

        // There is probably some better system for this..
        for _ in 0..program.len() {
            for distance in (1..=WAYPOINTS.len()).rev() {
                let target = (current_waypoint + distance as i64) % 6;
                if counts[target as usize] > 0 {
                     counts[target as usize] -= 1;
                     distance_travelled += dbg!((dbg!(target) - dbg!(current_waypoint) - 1).rem_euclid(6) + 1);
                     current_waypoint = target;
                     break;
                }
            }
        }

        Ok(distance_travelled)
    }
}
