use dsa_rust::selection_sort;
fn main() {
    let arr = vec![7, 5, 2, 46, 49, 2, 1];
    println!("before sorting: {arr:?}");
    let arr = selection_sort::selection_sort(arr);
    println!("after sorting: {arr:?}");
}
