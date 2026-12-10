use dsa_rust::linter;
fn main() {
    let code1 = "( var x = { y: [1, 2, 3] } )";
    let r = linter::bracket(code1);
    println!("{r:?}");
    let code2 = "( var x = { y: [1, 2, 3] } )";
    let r = linter::bracket(code2);
    println!("{r:?}");
}
