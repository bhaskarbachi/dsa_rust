use dsa_rust::intersection;
fn main() {
    let arr1 = vec![1, 2, 3, 4];
    let arr2 = vec![1, 2, 4, 5];
    println!(
        "intersectin of {arr1:?} and {arr2:?} is: {:?}",
        intersection::intersection(&arr1, &arr2)
    );
}
