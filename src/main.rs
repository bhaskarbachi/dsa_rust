use dsa_rust::binaryserach::binary_serach;
fn main() {
    let arr = vec![1, 2, 3, 4, 5, 6, 7];
    let index = binary_serach(&arr, 10);
    let Some(index) = index else {
        println!("Value not found");
        return;
    };
    println!("value found at: {index}");
}
