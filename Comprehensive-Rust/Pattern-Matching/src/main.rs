struct Move {
    delta: (i32, i32),
    repeat: i32
}

enum EnumResult {
    Ok(i32),
    Err(String)
}

fn divide(num: i32) -> EnumResult {
    if num % 2 == 0 {
        EnumResult::Ok(num / 2)
    } else {
        EnumResult::Err(String::from("Cannot be divided into equal parts"))
    }
}

fn let_else(string: Option<String>) -> Result<u32, String> {
    let extracted_value = if let Some(value) = string {
        value
    } else {
        return Err(String::from("Got None"))
    };

    let first_char = if let Some(value) = extracted_value.chars().next() {
        value
    } else {
        return Err(String::from("Got None"))
    };

    let digit = if let Some(value) = first_char.to_digit(16) {
        value
    } else {
        return Err(String::from("Got None"))
    };

    Ok(digit)
}

fn main() {
    let a = Move {
        delta: (5, 0),
        repeat: 1
    };

    match a {
        Move {delta: (0, 0), ..} => {
            println!("Standing still")
        },
        Move {delta: (x, 0), repeat} => {
            println!("{repeat} step x: {x}")
        },
        Move {delta: (0, y), repeat: 1} => {
            println!("Single step y: {y}")
        },
        _ => {
            println!("Other Move")
        }
    };

    let a = 99;

    match divide(a) {
        EnumResult::Ok(val) => {
            println!("{a} divided by 2 is {val}")
        },
        EnumResult::Err(val) => {
            println!("Sorry, {val}")
        }
    };

    let mut age: Option<i32> = Some(22);

    if let Some(value) = age {
        println!("Age: {value}");
    }

    age = None;

    if let Some(value) = age {
        println!("Age: {value}");
    } else {
        println!("No age")
    }

    let mut name = String::from("Comprehensive Rust 🦀");

    while let Some(char) = name.pop() {
        println!("{char}");

        // if char == 'R' {
        //     break;
        // }
    }

    let value = let_else(Some(String::from("1, Hello")));

    println!("{value:?}");
}