use dsa_rust::printer::Printer;
fn main() {
    let mut pr = Printer::new();
    pr.add("taks 1".into());
    pr.add("task 2".to_string());
    pr.add("task 3".to_owned());
    pr.run();
}
