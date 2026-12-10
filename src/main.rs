use dsa_rust::bubble_sort;
fn main() {
    let arr = vec![7, 2, 4, 3, 1, 5, 6];
    println!("before sorting: {arr:?}");
    let arr = bubble_sort::bubble_sort(arr);
    println!("sorted: {arr:?}");
}
