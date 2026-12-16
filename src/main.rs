use std::collections::HashMap;

use dsa_rust::dynamic;
fn main() {
    println!("{}", dynamic::fib(7, &mut HashMap::new()));
    println!("{}", dynamic::fib_2(7));
}
