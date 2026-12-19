use dsa_rust::tries::Trie;

fn main() {
    let mut trie = Trie::new();
    for w in ["car", "card", "care", "cat", "dog"] {
        trie.insert(w);
    }

    println!("{:?}", trie.auto_complete("car")); // ["car", "card", "care"]
    println!("{:?}", trie.auto_complete("ca")); // ["car", "card", "care", "cat"]
    println!("{:?}", trie.auto_complete("x")); // []
}
