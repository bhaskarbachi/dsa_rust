use dsa_rust::bs_tree::BSTree;

fn main() {
    let mut bt = BSTree::new();
    bt.insert(5);
    println!("{}", bt.insert(5));
    println!("{:?}", bt.find(&5));

    bt.insert(1);
    bt.insert(4);
    bt.insert(77);
    bt.insert(55);

    println!("{}", bt);
    println!();
    for i in bt.iter() {
        println!("{i}");
    }
}
