use dsa_rust::insertion_sort;
fn main() {
    let arr = vec![7, 2, 4, 3, 1, 1, 5, 6];
    println!("before sorting: {arr:?}");
    let arr = insertion_sort::insertion_sort(arr);
    println!("after sorted: {arr:?}");
}
