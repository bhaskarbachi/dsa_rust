use dsa_rust::graphs::Graph;

fn main() {
    let mut g = Graph::new();
    //crete new vertcies
    let alice = g.add_vertex("alice");
    let bob = g.add_vertex("bob");
    let cat = g.add_vertex("cat");
    let bat = g.add_vertex("bat");
    let jar = g.add_vertex("jar");

    //add adjacent connections(neighbors)

    //alice adjacent to bob and cynthina(and vice versa)
    g.add_adjacent_vertex(alice, bob).unwrap();
    g.add_adjacent_vertex(alice, cat).unwrap();
    g.add_adjacent_vertex(alice, bat).unwrap();
    g.add_adjacent_vertex(bob, cat).unwrap();
    g.add_adjacent_vertex(jar, bat).unwrap();

    println!("{:?}", g.bfs(0));
    println!("{:?}", g.dfs(0));
}
