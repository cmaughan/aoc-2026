//! A flat, row-major 2D grid indexed by `Point`.

use crate::point::{DIRS4, DIRS8, Point};
use std::fmt;
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T = u8> {
    pub width: i32,
    pub height: i32,
    pub data: Vec<T>,
}

impl Grid<u8> {
    /// Parses a block of text into a byte grid, one row per line.
    pub fn parse(input: &str) -> Self {
        Self::parse_with(input, |b| b)
    }
}

impl<T> Grid<T> {
    /// Parses a block of text, converting each byte with `f`.
    /// e.g. `Grid::parse_with(input, |b| b - b'0')` for a digit grid.
    pub fn parse_with(input: &str, mut f: impl FnMut(u8) -> T) -> Self {
        let mut width = 0;
        let mut height = 0;
        let mut data = Vec::with_capacity(input.len());
        for line in input.lines().filter(|l| !l.is_empty()) {
            let row = line.as_bytes();
            if height == 0 {
                width = row.len();
            }
            assert_eq!(row.len(), width, "ragged grid at row {height}");
            data.extend(row.iter().map(|&b| f(b)));
            height += 1;
        }
        Grid {
            width: width as i32,
            height,
            data,
        }
    }

    #[inline]
    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    #[inline]
    fn idx(&self, p: Point) -> usize {
        (p.y * self.width + p.x) as usize
    }

    /// Converts a flat `data` index back to its point.
    #[inline]
    pub fn point_of(&self, i: usize) -> Point {
        Point::new(i as i32 % self.width, i as i32 / self.width)
    }

    pub fn get_ref(&self, p: Point) -> Option<&T> {
        self.in_bounds(p).then(|| &self.data[self.idx(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.in_bounds(p) {
            let i = self.idx(p);
            Some(&mut self.data[i])
        } else {
            None
        }
    }

    /// Sets a cell; returns false (and does nothing) if out of bounds.
    pub fn set(&mut self, p: Point, v: T) -> bool {
        match self.get_mut(p) {
            Some(c) => {
                *c = v;
                true
            }
            None => false,
        }
    }

    /// Every point in the grid, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (w, h) = (self.width, self.height);
        (0..h).flat_map(move |y| (0..w).map(move |x| Point::new(x, y)))
    }

    /// `(point, &value)` for every cell, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, v)| (self.point_of(i), v))
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.data.chunks(self.width.max(1) as usize)
    }

    /// In-bounds orthogonal neighbours of `p`.
    pub fn neighbours4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        DIRS4
            .into_iter()
            .map(move |d| p + d)
            .filter(|&n| self.in_bounds(n))
    }

    /// In-bounds neighbours of `p` in all 8 directions.
    pub fn neighbours8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        DIRS8
            .into_iter()
            .map(move |d| p + d)
            .filter(|&n| self.in_bounds(n))
    }

    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            data: self.data.iter().map(f).collect(),
        }
    }
}

impl<T: Clone> Grid<T> {
    pub fn new(width: i32, height: i32, fill: T) -> Self {
        Grid {
            width,
            height,
            data: vec![fill; (width * height) as usize],
        }
    }

    /// Same shape as `self`, filled with `fill` (handy for visited/distance maps).
    pub fn same_size<U: Clone>(&self, fill: U) -> Grid<U> {
        Grid::new(self.width, self.height, fill)
    }
}

impl<T: Copy> Grid<T> {
    /// Value at `p`, or `None` if out of bounds.
    #[inline]
    pub fn get(&self, p: Point) -> Option<T> {
        self.get_ref(p).copied()
    }
}

impl<T: PartialEq> Grid<T> {
    /// First point (row by row) holding `v`.
    pub fn find(&self, v: T) -> Option<Point> {
        self.data
            .iter()
            .position(|c| *c == v)
            .map(|i| self.point_of(i))
    }

    /// Every point holding `v`.
    pub fn find_all(&self, v: T) -> impl Iterator<Item = Point> + '_ {
        self.data
            .iter()
            .enumerate()
            .filter(move |(_, c)| **c == v)
            .map(|(i, _)| self.point_of(i))
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        assert!(self.in_bounds(p), "{p} out of bounds");
        &self.data[self.idx(p)]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        assert!(self.in_bounds(p), "{p} out of bounds");
        let i = self.idx(p);
        &mut self.data[i]
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: &str = "#.^\n..#\n";

    #[test]
    fn parse_and_query() {
        let g = Grid::parse(G);
        assert_eq!((g.width, g.height), (3, 2));
        assert_eq!(g.find(b'^'), Some(Point::new(2, 0)));
        assert_eq!(g.get(Point::new(-1, 0)), None);
        assert_eq!(g[Point::new(2, 1)], b'#');
        assert_eq!(g.find_all(b'#').count(), 2);
        assert_eq!(g.neighbours4(Point::ZERO).count(), 2);
        assert_eq!(g.points().count(), 6);
        assert_eq!(g.to_string(), G);
    }

    #[test]
    fn digits_and_mutation() {
        let mut g = Grid::parse_with("12\n34", |b| b - b'0');
        assert_eq!(g.data, vec![1, 2, 3, 4]);
        g[Point::new(1, 1)] = 9;
        assert!(!g.set(Point::new(5, 5), 0));
        assert_eq!(g.get(Point::new(1, 1)), Some(9));
    }
}
