//! 2D integer points and grid directions.
//!
//! Convention: screen coordinates. `x` grows to the right, `y` grows *down*,
//! so `Point::UP` is `(0, -1)`. This matches `Grid` row/column layout.

use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const ZERO: Point = Point::new(0, 0);
    pub const UP: Point = Point::new(0, -1);
    pub const DOWN: Point = Point::new(0, 1);
    pub const LEFT: Point = Point::new(-1, 0);
    pub const RIGHT: Point = Point::new(1, 0);

    pub const fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    pub fn manhattan(self, other: Point) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// Rotate 90° clockwise (on screen, with y down).
    pub fn rotate_right(self) -> Point {
        Point::new(-self.y, self.x)
    }

    /// Rotate 90° anticlockwise (on screen, with y down).
    pub fn rotate_left(self) -> Point {
        Point::new(self.y, -self.x)
    }

    pub fn signum(self) -> Point {
        Point::new(self.x.signum(), self.y.signum())
    }

    /// The 4 orthogonal neighbours (not bounds checked).
    pub fn neighbours4(self) -> impl Iterator<Item = Point> {
        DIRS4.into_iter().map(move |d| self + d)
    }

    /// The 8 surrounding neighbours (not bounds checked).
    pub fn neighbours8(self) -> impl Iterator<Item = Point> {
        DIRS8.into_iter().map(move |d| self + d)
    }
}

/// Orthogonal directions, clockwise from up.
pub const DIRS4: [Point; 4] = [Point::UP, Point::RIGHT, Point::DOWN, Point::LEFT];

/// Diagonal directions, clockwise from up-right.
pub const DIAGONALS: [Point; 4] = [
    Point::new(1, -1),
    Point::new(1, 1),
    Point::new(-1, 1),
    Point::new(-1, -1),
];

/// All 8 directions, clockwise from up.
pub const DIRS8: [Point; 8] = [
    Point::new(0, -1),
    Point::new(1, -1),
    Point::new(1, 0),
    Point::new(1, 1),
    Point::new(0, 1),
    Point::new(-1, 1),
    Point::new(-1, 0),
    Point::new(-1, -1),
];

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point::new(x, y)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<i32> for Point {
    type Output = Point;
    fn mul(self, s: i32) -> Point {
        Point::new(self.x * s, self.y * s)
    }
}

impl Neg for Point {
    type Output = Point;
    fn neg(self) -> Point {
        Point::new(-self.x, -self.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, o: Point) {
        *self = *self + o;
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, o: Point) {
        *self = *self - o;
    }
}

/// One of the four orthogonal headings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    /// Clockwise from up.
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    pub fn delta(self) -> Point {
        match self {
            Dir::Up => Point::UP,
            Dir::Right => Point::RIGHT,
            Dir::Down => Point::DOWN,
            Dir::Left => Point::LEFT,
        }
    }

    pub fn turn_right(self) -> Dir {
        Dir::ALL[(self as usize + 1) % 4]
    }

    pub fn turn_left(self) -> Dir {
        Dir::ALL[(self as usize + 3) % 4]
    }

    pub fn opposite(self) -> Dir {
        Dir::ALL[(self as usize + 2) % 4]
    }

    /// Parses the usual AoC direction markers: `^>v<`, `UDLR` and `NESW`.
    pub fn from_byte(b: u8) -> Option<Dir> {
        match b {
            b'^' | b'U' | b'N' => Some(Dir::Up),
            b'>' | b'R' | b'E' => Some(Dir::Right),
            b'v' | b'D' | b'S' => Some(Dir::Down),
            b'<' | b'L' | b'W' => Some(Dir::Left),
            _ => None,
        }
    }
}

impl Add<Dir> for Point {
    type Output = Point;
    fn add(self, d: Dir) -> Point {
        self + d.delta()
    }
}

impl AddAssign<Dir> for Point {
    fn add_assign(&mut self, d: Dir) {
        *self = *self + d;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dir_turns() {
        assert_eq!(Dir::Up.turn_right(), Dir::Right);
        assert_eq!(Dir::Up.turn_left(), Dir::Left);
        assert_eq!(Dir::Left.opposite(), Dir::Right);
        for d in Dir::ALL {
            assert_eq!(d.delta().rotate_right(), d.turn_right().delta());
            assert_eq!(d.delta().rotate_left(), d.turn_left().delta());
        }
    }

    #[test]
    fn point_ops() {
        let p = Point::new(2, 3);
        assert_eq!(p + Dir::Up, Point::new(2, 2));
        assert_eq!(p * 2 - p, p);
        assert_eq!(p.manhattan(Point::ZERO), 5);
        assert_eq!(p.neighbours8().count(), 8);
    }
}
