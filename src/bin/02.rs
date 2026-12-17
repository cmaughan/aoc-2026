advent_of_code::solution!(2);

use itertools::Itertools;

const WAYPOINTS: &[u8] = b"roygbv";

pub fn part_one(input: &str) -> Option<u64> {
    let mut index: usize = 0;
    for ch in input.trim().as_bytes() {
        index = index + 1;
        while WAYPOINTS[index % 6] != *ch {
            index = index + 1;
        }
    }
    Some(index as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = input.trim().bytes().counts();
    let mut index: usize = 0;

    loop {
        let old_index = index;
        for i in (1..=6).rev() {
            if let Some(count) = counts.get_mut(&WAYPOINTS[(index + i) % 6]) {
                if *count > 0 {
                    *count = *count - 1;
                    index = index + i;
                    break;
                }
            }
        }
        if index == old_index {
            break;
        }
    }

    Some(index as u64)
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
