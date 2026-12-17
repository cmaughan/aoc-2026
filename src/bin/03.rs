advent_of_code::solution!(3);

use advent_of_code::Grid;
use advent_of_code::Point;

// OK:
// Sort all trees into equal columns and equal rows
pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let mut count: u64 = 0;
    let grid_x = grid[0].len();
    let grid_y = grid.len();
    for y in 0..(grid_y - 1) {
        for x in 0..(grid_x - 1) {
            if grid[y][x] == b'#' {
                for xx in (x + 1)..grid_x {
                    if grid[y][xx] == b'#' {
                        for yy in (y + 1)..grid_y {
                            if grid[yy][xx] == b'#' && grid[yy][x] == b'#' {
                                if (yy - y) == (xx - x) {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = Grid::parse(input);
    let points: Vec<Point> = grid.find_all(b'#').collect();
    let is_point = |p: Point| grid.get(p) == Some(b'#');

    let mut count = 0;

    for (i, &a) in points.iter().enumerate() {
        for &b in points.iter().skip(i + 1) {
            let dir = b - a;
            if dir.x <= 0 || dir.y < 0 {
                continue; // only one of the square's 4 sides has this direction
            }
            let r = dir.rotate_right();
            if is_point(b + r) && is_point(a + r) {
                count = count + 1;
            }
        }
    }

    Some(count)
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
