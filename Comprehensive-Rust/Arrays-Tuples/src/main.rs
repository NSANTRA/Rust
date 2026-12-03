fn main() {
    let arr: [u32; 5] = [1, 2, 3, 4, 5];
    println!("Array: {arr:#?}");
    let a: u32 = arr[2];
    println!("Third element: {a:#?}");          // println! macro can print variables in this manner only when that variable is typed-hinted beforehand.
    println!("Third element (Traditional println!): {}", arr[2]);
    
    let tuple: (u32, bool, String) = (101, true, String::from("Hello, Rover"));
    println!("Tuple: {tuple:#?}")
}