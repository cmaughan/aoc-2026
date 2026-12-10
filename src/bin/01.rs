advent_of_code::solution!(1);

use itertools::Itertools;
use std::collections::HashMap;

fn count_map(input: &str) -> HashMap<i64, usize> {
    input.lines().map(|a| a.parse().unwrap()).counts();
}

pub fn part_one(input: &str) -> Option<u64> {
    let ret: i64 = count_map(input)
        .iter()
        .k_largest_by_key(3, |&(_, c)| c)
        .map(|(key, _)| key)
        .product();
    Some(ret as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ret: i64 = count_map(input)
        .iter()
        .k_smallest_by_key(3, |&(_, c)| c)
        .map(|(key, _)| key)
        .product();
    Some(ret as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
