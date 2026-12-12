use rand::prelude::*;

fn main() {
    let x = rand::rng().random_range(1..=25);
    println!("Random number from 0 to 25: {x}");
}
