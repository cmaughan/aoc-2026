//! Small collection helpers.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// Groups `(key, value)` pairs into `key -> set of values`.
/// e.g. ordering rules `a|b` into `a -> {b, ...}`.
pub fn multimap<K, V>(pairs: impl IntoIterator<Item = (K, V)>) -> HashMap<K, HashSet<V>>
where
    K: Eq + Hash,
    V: Eq + Hash,
{
    let mut m: HashMap<K, HashSet<V>> = HashMap::new();
    for (k, v) in pairs {
        m.entry(k).or_default().insert(v);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_pairs() {
        let m = multimap([(1, 2), (1, 3), (2, 3), (1, 2)]);
        assert_eq!(m[&1].len(), 2);
        assert!(m[&2].contains(&3));
    }
}
