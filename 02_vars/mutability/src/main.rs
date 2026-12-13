fn main() {
    let x = 3;
    let y = 5;
    
    let mut z = 7;
    println!("z = {z}");

    z = x;
    println!("z = {z}");
    
    z = y;
    println!("y = {y}");

    x = y; // shit
    println!("x = {x}");
}
