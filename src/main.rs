use dsa_rust::duplicate;
fn main() {
    let arr = vec![7, 2, 4, 3, 1, 1, 5, 6];
    if duplicate::has_duplicate(&arr) {
        println!("duplicate values present in arr: {arr:?}");
    } else {
        println!("no duplicated values present in arr: {arr:?}");
    }
}
