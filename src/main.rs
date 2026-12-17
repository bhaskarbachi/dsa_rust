use std::vec;

use dsa_rust::quick_select;
use dsa_rust::quick_sort;

fn main() {
    let mut arr = vec![22, 7, 3, 3, 64, 152, 2];
    let len = arr.len();
    quick_sort::quick_sort(&mut arr, 0, len - 1);
    println!("{arr:?}");

    let mut arr2 = vec![22, 7, 3, 3, 64, 152, 2];
    println!("{}", quick_select::quick_select(&mut arr2, 2, 0, len - 1));
}
