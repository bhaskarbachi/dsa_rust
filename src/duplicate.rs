use std::collections::HashSet;
use std::hash::Hash;

/// has_duplicate takes array ref find if any value repeated more than one.
pub fn has_duplicate<T: Eq + Hash>(arr: &[T]) -> bool {
    let mut hs = HashSet::new();
    for val in arr {
        // insert return false if val is already present in set.
        if !hs.insert(val) {
            return true;
        }
    }
    false
}
