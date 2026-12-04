use std::fmt::Debug;

fn pick<T>(condition: bool, left: T, right: T) -> T {
    if condition {
        return left
    }
    right
}

fn duplicate<T: Clone + Debug>(a: T) -> (T, T) {
    (a.clone(), a.clone())
}

#[derive(Clone, Debug)]
struct NotCloneable;

fn add(value: impl Into<u32>) -> u32 {
    value.into() + 42000000
}

fn pairs(value: u32) -> impl Debug {
    (value + 1, value + 2)
}

struct Dog {
    name: String
}

struct Cat {
    age: u32
}

trait Pet {
    fn talk(&self) -> String;
}

impl Pet for Dog {
    fn talk(&self) -> String {
        format!("Woof, my name is {}", self.name)
    }
}

impl Pet for Cat {
    fn talk(&self) -> String {
        format!("Meow, I am {} years old", self.age)
    }
}

// fn generic(pet: &impl Pet) {
//     println!("{}", pet.talk())
// }

fn generic<T: Pet>(pet: &T) {
    println!("{}", pet.talk());
}

fn dynamic(pet: &dyn Pet) {
    println!("{}", pet.talk())
}

fn main() {
    println!("picked a number: {:?}", pick(true, 222, 333));

    println!("Duplicates: {:?}", duplicate(1));
    println!("Duplicates: {:?}", duplicate(NotCloneable));

    println!("Adding 1 to 42M: {}", add(1u32));
    println!("Pairs: {:?}", pairs(42));

    let dog: Dog = Dog {
        name: String::from("Fido")
    };
    let cat: Cat = Cat {
        age: 2
    };

    generic(&dog);
    dynamic(&dog);

    generic(&cat);
    dynamic(&cat);
}
