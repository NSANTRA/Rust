#[derive(Debug)]
struct User {
    id: u64,
    name: String
}

impl Drop for User {
    fn drop(&mut self) {
        println!("Dropping user: {}", self.name)
    }
}

fn main() {
    let user: User = User {
        id: 1,
        name: String::from("Rover")
    };
    println!("Hello, {:?}", user);
}