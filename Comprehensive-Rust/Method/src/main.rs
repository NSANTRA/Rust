struct Car {
    model: String,
    color: String,
    variants: Vec<String>
}

impl Car {
    fn new(model: String, color: String) -> Self {
        Car {
            model,
            color,
            variants: Vec::new()
        }
    }

    fn add_variant(&mut self, variant: String) {
        self.variants.push(variant);
    }

    fn print_variants(&self) {
        println!("Variants: {:#?}", self.variants);
    }

    fn print_car(&self) {
        println!("Car Details: ");
        println!("Car Model: {}", self.model);
        println!("Color: {}", self.color);
        println!("Variants: {}", self.variants.join(", "));
    }
}

fn main() {
    let mut car = Car::new(
        String::from("Nexon"),
        String::from("Black")
    );

    car.add_variant(String::from("XZA+"));
    car.add_variant(String::from("XZA"));
    car.add_variant(String::from("XZ"));

    car.print_variants();

    car.print_car();
}