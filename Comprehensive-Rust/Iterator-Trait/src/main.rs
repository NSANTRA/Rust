#[derive(Clone)]
struct Slice<'a, T> {
    slice: &'a [T],
    index: usize,
}

impl<'a, T> Iterator for Slice<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index == self.slice.len() {
            None
        } else {
            let next = &self.slice[self.index];
            self.index += 1;
            Some(next)
        }
    }
}

fn main() {
    let _string: Vec<char> = String::from("Hello, Rover").chars().collect();
    let numbers: Vec<u64> = vec![1, 2, 3, 4];

    // let slice: Slice<char> = Slice {
    //     slice: &string,
    //     index: 0
    // };
    let slice: Slice<u64> = Slice {
        slice: &numbers,
        index: 0,
    };

    let collection: Vec<&u64> = slice
        .clone()
        .collect();

    let result: u64 = slice
        .clone()
        .filter(|x| *x % 2 != 0)
        .map(|x| x * x)
        .sum();

    println!("Sum of numbers: {:?} is {:?}", numbers, result);
    println!("Collection: {collection:?}");

    for &element in slice {
        print!("{}", element);
    }
}
