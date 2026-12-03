fn main() {
    let mut a: String = String::from("Hello, Rover");

    // let s1: &str = "Rust";
    let s2: &mut str = &mut a[..5];
    s2.make_ascii_uppercase();

    println!("s2: {s2}", );

    a.push_str("\n~Wuthering, Waves");

    println!("a: {a}");
}