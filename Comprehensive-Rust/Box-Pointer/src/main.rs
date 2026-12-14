struct Dog {
    name: String,
    age: u64
}

struct Cat {
    age: u64
}

trait Pet {
    fn talk(&self) -> String;
}

impl Pet for Dog {
    fn talk(&self) -> String {
        format!("Woof! My name is {}. I am {} years old", self.name, self.age)
    }
}

impl Pet for Cat {
    fn talk(&self) -> String {
        format!("Meow! I am {} years old", self.age)
    }
}

fn main() {
    let pointer: Box<u64> = Box::new(5u64);
    println!("Box Pointer: {}", *pointer);
    println!("Box Pointer: {}", &pointer);
    println!("Box Pointer: {}", pointer);

    let pets: Vec<Box<dyn Pet>> = vec![
        Box::new(Dog {
            name: "Fido".to_string(),
            age: 5
        }),
        Box::new(Cat {
            age: 4
        })
    ];

    for pet in pets {
        println!("{}", pet.talk());
    }
}
