use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct TrieNode {
    children: HashMap<char, TrieNode>,
    is_end: bool,
}

#[derive(Debug, Default)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Self::default()
    }

    /// find is given word present in Trie.
    pub fn search(&self, word: &str) -> bool {
        self.find(word).map_or(false, |n| n.is_end)
    }

    /// find s last char node, if not returns None.
    pub fn find(&self, s: &str) -> Option<&TrieNode> {
        let mut curr = &self.root;
        for c in s.chars() {
            curr = curr.children.get(&c)?;
        }
        Some(curr)
    }

    /// insert s into Trie.
    pub fn insert(&mut self, word: &str) {
        let mut curr = &mut self.root;
        for c in word.chars() {
            curr = curr.children.entry(c).or_default();
        }
        curr.is_end = true;
    }

    /// find all stored words of given prefix
    pub fn auto_complete(&self, prefix: &str) -> Vec<String> {
        let mut results = Vec::new();
        if let Some(node) = self.find(prefix) {
            let mut curr = prefix.to_string();
            Self::collect(node, &mut curr, &mut results)
        }
        results.sort(); //optional
        results
    }

    fn collect(node: &TrieNode, curr: &mut String, results: &mut Vec<String>) {
        if node.is_end {
            results.push(curr.clone());
        }

        for (&ch, child) in &node.children {
            curr.push(ch);
            Self::collect(child, curr, results);
            curr.pop();
        }
    }
}
