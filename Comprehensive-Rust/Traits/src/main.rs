trait Animal {
    fn leg_counts(&self) -> u32;
}

trait Pet: Animal {
    fn talk(&self) -> String;

    fn greet(&self) {
        println!("What's your name? {}", self.talk())
    }
}

struct Dog {
    name: String
}

struct Cat {
    name: String
}

impl Pet for Dog {
    fn talk(&self) -> String {
        format!("Woof, my name is {}", self.name)
    }
}

impl Animal for Dog {
    fn leg_counts(&self) -> u32 {
        4
    }
}

impl Pet for Cat {
    fn talk(&self) -> String {
        format!("Meow, my name is {}", self.name)
    }
}

impl Animal for Cat {
    fn leg_counts(&self) -> u32 {
        4
    }
}

struct Celsius(f64);
#[derive(Debug)]
struct Fahrenheit(f64);

trait Convert {
    type Output;

    fn convert(&self) -> Self::Output;
}

impl Convert for Celsius {
    type Output = Fahrenheit;

    fn convert(&self) -> Self::Output {
        Fahrenheit((self.0 * (9.0 / 5.0)) + 32.0)
    }
}

#[derive(Debug)]
struct User {
    id: u64,
    name: String
}

impl Default for User {
    fn default() -> Self {
        Self {
            id: 1,
            name: String::from("John Doe")
        }
    }
}

fn main() {
    let dog: Dog = Dog {
        name: String::from("Fido")
    };

    dog.talk();
    dog.greet();
    println!("My pet {} has {} legs", dog.name, dog.leg_counts());

    let cat: Cat = Cat {
        name: String::from("Kuro")
    };

    cat.talk();
    cat.greet();
    println!("My pet {} has {} legs", cat.name, cat.leg_counts());

    let temperature: Celsius = Celsius(45.5);

    println!("{:?} Celsius is {:?} Fahrenheit", temperature.0, temperature.convert().0);

    println!("User: {:?}", User::default());

    let user: User = User {
        id: 5,
        // ..User::default(),
        name: String::from("Fido")
    };

    println!("User: {:?}", user);
    println!("User name: {}\nUser ID: {}", user.name, user.id);

    let no_user: Option<User> = None;
    println!("User: {:?}", no_user.unwrap_or_default());
}
