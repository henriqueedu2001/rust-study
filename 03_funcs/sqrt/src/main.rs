use std::io;
use std::io::Write;

fn sqrt(x: f64, eps: f64) -> (f64, f64, u32) {
    let mut curr_sqrt: f64;
    let mut error: f64;
    let mut count: u32 = 0;

    // initial guess
    curr_sqrt = (1.0 + x) / 2.0;

    loop {
        let prev_sqrt = curr_sqrt;
        curr_sqrt = (prev_sqrt + x / prev_sqrt) / 2.0;
        error = (curr_sqrt - prev_sqrt).abs();
        count = count + 1;

        println!("curr_sqrt = {curr_sqrt}, error = {error}");

        if error < eps {
            break;
        }
    }

    return (curr_sqrt, error, count);
}

fn main() {
    let mut input = String::new();
    let mut eps = String::new();

    print!("Enter the input number: ");
    let _ = io::stdout().flush();
    io::stdin().read_line(& mut input).expect("Fail to read line");

    print!("Enter the eps tolerance: ");
    let _ = io::stdout().flush();
    io::stdin().read_line(& mut eps).expect("Fail to read line");

    let input: f64 = input.trim().parse().unwrap();
    let eps: f64 = eps.trim().parse().unwrap();

    let (sqrt_r, sqrt_e, sqrt_n): (f64, f64, u32) = sqrt(input, eps);

    println!("sqrt(2): {sqrt_r} ({sqrt_n} epochs with error {sqrt_e})");
}
