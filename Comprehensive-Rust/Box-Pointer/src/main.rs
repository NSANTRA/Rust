fn main() {
    let pointer: Box<u64> = Box::new(5u64);
    println!("Box Pointer: {}", *pointer);
    println!("Box Pointer: {}", &pointer);
    println!("Box Pointer: {}", pointer);
}
