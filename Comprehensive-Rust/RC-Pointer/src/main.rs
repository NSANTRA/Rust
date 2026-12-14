use std::rc::Rc;

fn main() {
    let a: Rc<i32> = Rc::new(10);
    let b: Rc<i32> = Rc::clone(&a);
    let count: usize = Rc::strong_count(&a);

    println!("A: {a}");
    println!("B: {b}");
    println!("Count: {count}");
}