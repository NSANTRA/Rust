fn collatz_length(mut n: i32) -> u32 {
    let mut count: u32 = 0;

    loop {
        if n == 1 {
            count += 1;
            break
        } else {
            if n % 2 == 0 {
                n /= 2;
                count += 1;
            } else {
                n = n * 3 + 1;
                count += 1
            }
        }
    }

    count
}

fn main() {
    println!("Length: {}", collatz_length(3));
}