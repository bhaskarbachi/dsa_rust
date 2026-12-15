use dsa_rust::recursion;
fn main() {
    let mut a = vec![1, 2, 3, 4];
    recursion::double_v2(&mut a);
    println!("{a:?}");
}
