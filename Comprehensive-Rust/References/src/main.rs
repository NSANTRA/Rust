fn main() {
    let mut a: char = 'A';
    let b: char = 'B';

    let mut r: &char = &mut a;
    dbg!(r);
    r = &b;
    dbg!(r);
    dbg!(*r);

    let a: [i32; 6] = [10, 20, 30, 40, 50, 60];
    let s: &[i32] = &a[2..5];
    let t = &s[..2];

    println!("s: {s:#?}");
    println!("t: {t:#?}");
}
