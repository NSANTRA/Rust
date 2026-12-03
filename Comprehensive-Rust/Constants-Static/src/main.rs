const fn set_age(age: u32) -> u32 {
    age
}

const AGE: u32 = set_age(32);

const WEIGHT: u32 = 70;
static HEIGHT: u32 = 168;

fn get_height() -> &'static u32 {
    &HEIGHT
}

fn main() {
    println!("{}", set_age(32));
    println!("{AGE}");

    let a: &u32 = &WEIGHT;
    let b: &u32 = &WEIGHT;

    let c: &u32 = &HEIGHT;
    let d: &u32 = &HEIGHT;

    println!("a: {:p}", a);
    println!("b: {:p}", b);
    println!("c: {:p}", c);
    println!("d: {:p}", d);

    println!("Get Height: {}", get_height());
}