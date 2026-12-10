use std::{collections::HashSet, hash::Hash};

pub fn intersection<T: Eq + Hash + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    // find bigger array
    let (bigger_array, smaller_array) = if a.len() > b.len() { (a, b) } else { (b, a) };

    // put bigger array in hash set
    let hs: HashSet<&T> = bigger_array.iter().collect();

    //find common values b/w bigger and smaller array
    smaller_array
        .iter()
        .filter(|val| hs.contains(val))
        .cloned()
        .collect()
}
