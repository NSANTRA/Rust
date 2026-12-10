use std::ops::Deref;

fn greet(name: &str) {
    println!("Hello, {}!", name);
}
fn main() {
    let mut a: String = String::from("Hello, Rover");

    // let s1: &str = "Rust";
    let s2: &mut str = &mut a[..5];
    s2.make_ascii_uppercase();

    println!("s2: {s2}", );

    a.push_str("\n~Wuthering, Waves");

    println!("a: {a}");

    let s1 = String::from("Hello, Rover");
    println!("Size of s1: {}", s1.len());

    let char: char = s1.chars().nth(0).unwrap();
    println!("Size of char {}: {}", char, char.len_utf8());

    let s3 = &*s1;
    println!("s3: {s3}");

    let s3 = s1.deref();
    println!("s3: {s3}");

    let s3 = &s1;

    greet(&String::from("Rover"));
}