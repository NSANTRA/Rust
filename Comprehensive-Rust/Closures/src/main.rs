fn main() {
    let double = |value| value * 2;

    let add_one = |value: f64| -> f64 { value + 1.0 };

    println!("Double({}) -> {}", 2, double(2));
    println!("Adding 1 to {} -> {}", 3, add_one(3f64));

    let max_value: u32 = 10;

    let clamp = |value| {
        if value > max_value {
            return value
        }
        return max_value
    };

    println!("Max Value -> {} | Value of clamp is {}", max_value, clamp(20));
}
