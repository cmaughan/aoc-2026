//! Input parsing helpers.

use std::fmt::Debug;
use std::str::FromStr;

/// Every integer in `s`, ignoring any other text.
///
/// A `-` directly before a digit makes it negative, unless the `-` follows a
/// digit (so ranges like `"1-3"` give `[1, 3]`, but `"x=-3"` gives `[-3]`).
/// Use [`uints`] to never treat `-` as a sign.
///
/// ```ignore
/// let v: Vec<i64> = ints("190: 10 19, x=-4");  // [190, 10, 19, -4]
/// ```
pub fn ints<T>(s: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    scan_numbers(s, true)
}

/// Every unsigned integer in `s`; `-` is treated as a separator.
pub fn uints<T>(s: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    scan_numbers(s, false)
}

fn scan_numbers<T>(s: &str, signed: bool) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let neg = signed && i > 0 && b[i - 1] == b'-' && (i < 2 || !b[i - 2].is_ascii_digit());
            let start = if neg { i - 1 } else { i };
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push(s[start..i].parse().unwrap());
        } else {
            i += 1;
        }
    }
    out
}

/// One `Vec` per line of whitespace-separated values.
pub fn rows<T>(input: &str) -> Vec<Vec<T>>
where
    T: FromStr,
    T::Err: Debug,
{
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.split_ascii_whitespace()
                .map(|v| v.parse().unwrap())
                .collect()
        })
        .collect()
}

/// Whitespace-separated values, gathered by column (the transpose of [`rows`]).
/// Rows shorter than the first row just don't contribute to the missing columns.
pub fn columns<T>(input: &str) -> Vec<Vec<T>>
where
    T: FromStr,
    T::Err: Debug,
{
    let mut cols: Vec<Vec<T>> = Vec::new();
    for row in rows::<T>(input) {
        for (i, v) in row.into_iter().enumerate() {
            if i == cols.len() {
                cols.push(Vec::new());
            }
            cols[i].push(v);
        }
    }
    cols
}

/// Splits input into blank-line-separated sections (tolerates `\r\n`).
pub fn sections(input: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut end = 0;
    let mut pos = 0;
    for line in input.split_inclusive('\n') {
        let blank = line.trim().is_empty();
        if blank {
            if let Some(s) = start.take() {
                out.push(&input[s..end]);
            }
        } else {
            start.get_or_insert(pos);
            end = pos + line.trim_end().len();
        }
        pos += line.len();
    }
    if let Some(s) = start {
        out.push(&input[s..end]);
    }
    out
}

/// Reads a run of ASCII digits from the front of `bytes`.
/// Returns `(value, digits_consumed)`, or `None` if `bytes` doesn't start with a digit.
pub fn take_uint(bytes: &[u8]) -> Option<(u64, usize)> {
    let n = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if n == 0 {
        return None;
    }
    let v = bytes[..n]
        .iter()
        .fold(0u64, |acc, &b| acc * 10 + (b - b'0') as u64);
    Some((v, n))
}

/// Does `bytes[at..]` start with `pat`? (False rather than panicking past the end.)
pub fn starts_with_at(bytes: &[u8], at: usize, pat: &[u8]) -> bool {
    bytes.get(at..).is_some_and(|s| s.starts_with(pat))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_handles_signs() {
        assert_eq!(ints::<i64>("190: 10 19, x=-4"), vec![190, 10, 19, -4]);
        assert_eq!(ints::<i32>("1-3 a"), vec![1, 3]);
        assert_eq!(ints::<i32>("-7"), vec![-7]);
        assert_eq!(uints::<u32>("p=-3,4"), vec![3, 4]);
        assert!(ints::<i32>("none").is_empty());
    }

    #[test]
    fn rows_and_columns() {
        let input = "3   4\n4   3\n2   5\n";
        assert_eq!(rows::<i32>(input)[1], vec![4, 3]);
        let c = columns::<i32>(input);
        assert_eq!(c, vec![vec![3, 4, 2], vec![4, 3, 5]]);
    }

    #[test]
    fn sections_split() {
        assert_eq!(sections("a\nb\n\nc\n"), vec!["a\nb", "c"]);
        assert_eq!(sections("a\r\n\r\n\r\nb\r\n"), vec!["a", "b"]);
    }

    #[test]
    fn byte_scanning() {
        let s = b"mul(12,3)";
        assert!(starts_with_at(s, 0, b"mul("));
        assert!(!starts_with_at(s, 8, b"mul("));
        assert_eq!(take_uint(&s[4..]), Some((12, 2)));
        assert_eq!(take_uint(&s[6..]), None);
    }
}
