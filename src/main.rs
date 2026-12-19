use dsa_rust::heap::Heap;

fn main() {
    let mut mh = Heap::new();

    mh.insert(5);
    println!("{:?}", mh);
    mh.insert(41);
    mh.insert(8);
    println!("{:?}", mh);

    println!("{:?}", mh.peek());
    println!("{:?}", mh.pop());
    println!("{:?}", mh);
}
