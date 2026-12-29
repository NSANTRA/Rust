use outer::Foo; // Used as a namespace
use outer::inner;
use garden::plant;
mod garden;

mod outer {
    fn private() {
        println!("outer::private");
    }

    pub fn public() {
        println!("outer::public");
    }

    #[derive(Debug)]
    pub struct Foo {
        pub value: usize,
        is_big: bool,
    }

    impl Foo {
        pub fn new(value: usize) -> Self {
            Foo {
                value,
                is_big: value > 100,
            }
        }
    }

    pub mod inner {
        fn private() {
            println!("outer::inner::private");
        }

        pub fn public() {
            println!("outer::inner::public");
        }

        use super::Foo;

        pub fn print_foo(foo: &Foo) {
            println!("Foo: {:#?}", foo);
        }
    }
}

fn main() {
    outer::public();
    // inner::public();           // Unless the inner mod is declared public, it cannot be accessed.
    let foo: Foo = Foo::new(200);
    inner::print_foo(&foo);
}
