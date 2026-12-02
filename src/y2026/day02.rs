use elfcode::prelude::*;

pub struct Day02;

// Infinitely repeating
const WAYPOINTS: &[u8] = b"roygbv";

impl Solution for Day02 {
    type Input<'a> = Vec<usize>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        raw
            .trim()
            .bytes()
            .map(|b| {
                WAYPOINTS
                    .iter()
                    .position(|&c| c == b)
                    .map(|i| i as usize)
                    .with_context(|| format!("unknown waypoint {:?}", b as char))
            })
            .collect()
    }

    fn part1(program: &Self::Input<'_>) -> Result<impl Answer> {
        let mut current_waypoint = 0;
        let mut distance_travelled = 0;

        for &target in program {
            distance_travelled += distance_between(current_waypoint, target);
            current_waypoint = target;
        }

        Ok(distance_travelled)
    }

    fn part2(program: &Self::Input<'_>) -> Result<impl Answer> {
        let mut counts = [0usize; WAYPOINTS.len()];
        for &waypoint in program {
            counts[waypoint] += 1;
        }

        let mut current_waypoint = 0;
        let mut distance_travelled = 0;

        for _ in 0..program.len() {
            for distance in (1..=WAYPOINTS.len()).rev() {
                let target = waypoint_after_moving(current_waypoint, distance);
                if counts[target] > 0 {
                     counts[target] -= 1;
                     distance_travelled += distance;
                     current_waypoint = target;
                     break;
                }
            }
        }

        Ok(distance_travelled)
    }
}

fn waypoint_after_moving(from: usize, distance: usize) -> usize {
    (from + distance) % WAYPOINTS.len()
}

fn distance_between(from: usize, to: usize) -> usize {
    (1..=WAYPOINTS.len())
        .find(|&distance| waypoint_after_moving(from, distance) == to)
        .expect("every color comes up within one lap")
}
