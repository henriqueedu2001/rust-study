use std::cmp::Ordering;

fn greatest(x: i32, y: i32) -> i32 {
    let r: i32;
    
    match x.cmp(&y) {
        Ordering::Less => { r = y },
        Ordering::Equal => { r = y },
        Ordering::Greater => { r = x },
    }

    r
}

fn main() {
    let x: i32 = 13;
    let y: i32 = 16;
    let r: i32 = greatest(x, y);

    println!("Greatest from (x, y) = ({x}, {y}) is r = {r}");
}