struct Laptop {
    brand: String,
    quantity: u8,
    price_each: i32,
}

impl Laptop {
    fn cost(&self) -> i32 {
        3 * self.price_each
    }
}

fn main() {
    // Initialize Laptop structs
    let lap1 = Laptop {
        brand: String::from("HP"),
        quantity: 10,
        price_each: 650_000,
    };

    let lap2 = Laptop {
        brand: String::from("IBM"),
        quantity: 6,
        price_each: 755_000,
    };

    let lap3 = Laptop {
        brand: String::from("Toshiba"),
        quantity: 10,
        price_each: 550_000,
    };

    let lap4 = Laptop {
        brand: String::from("Dell"),
        quantity: 4,
        price_each: 850_000,
    };

    let total_cost =
        lap1.cost() + lap2.cost() + lap3.cost() + lap4.cost();

    println!("Total cost is ₦{}", total_cost);
}

