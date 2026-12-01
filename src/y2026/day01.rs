use std::collections::HashMap;

use elfcode::prelude::*;

pub struct Day01;

impl Solution for Day01 {
    type Input<'a> = Vec<(u32, usize)>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        // Convert each line to a u32
        let nums = raw
            .lines()
            .map(|num_string| num_string.parse::<u32>())
            .collect::<Result<Vec<u32>, _>>()?;

        // Count the usages for each number
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for num in nums {
            *counts.entry(num).or_insert(0) += 1
        }

        // Sort by the usage count
        let mut count_vec: Vec<_> = counts.into_iter().collect();
        count_vec.sort_by(|a, b| b.1.cmp(&a.1));

        Ok(count_vec)
    }

    fn part1(count_vec: &Self::Input<'_>) -> Result<impl Answer> {
        // Multiple the top 3 together
        let result: u32 = count_vec[..3]
            .iter()
            .fold(1, |acc, v| acc * v.0);

        Ok(result)
    }

    fn part2(count_vec: &Self::Input<'_>) -> Result<impl Answer> {
        // Multiple the bottom 3 together
        let result: u32 = count_vec[count_vec.len() - 3..]
            .iter()
            .fold(1, |acc, v| acc * v.0);

        Ok(result)
    }
}
