// We specify a lifetime because Rust cannot infer which input reference's lifetime is associated with the returned reference.
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        return s1
    }
    s2
}

fn main() {
    let a: &str = "Fido";
    let b: &str = "Kuro";
    println!("Longest string between {} and {} is {}.", a, b, longest(a, b));
}