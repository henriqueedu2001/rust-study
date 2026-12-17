fn fac(n: i64) -> i64 {
    let mut r: i64 = 1;
    
    for i in 0..n {
        r *= i + 1;
    }

    return r;
}

fn pot(x: f64, n: i64) -> f64 {
    let mut r: f64 = 1.0;

    for _ in 0..n {
        r *= x;
    }

    return r;
}

fn it_a(a: f64, x: f64, n: i64) -> f64 {
    let r: f64 = a + (pot(x, n) / fac(n) as f64);
    return r;
}

fn it_b(b: f64, x: f64) -> f64 {
    let r = 0.5 * (b + x/b);
    return r;
}

fn main() {
    let x: f64 = 2.0;
    
    let it_num_default: i64 = 10;
    let it_num_mixed: i64 = 20;

    /* default sequence */
    let mut a: f64 = 0.0;
    let mut b: f64 = 1.0;
    let mut eps_default: f64 = 0.0;
    let mut eps_mixed: f64 = 0.0;

    println!("Iterating over a_n:");
    for i in 0..it_num_default {
        println!("#it{i}: a = {a}");
        a = it_a(a, x, i);
    }

    println!("Iterating over b_n:");
    for i in 0..it_num_default {
        println!("#it{i}: b = {b}");
        let aux: f64 = b;
        b = it_b(b, a);
        eps_default = (b - aux).abs();
    }

    println!();
    
    /* mixed sequence */
    a = 0.0;
    b = 1.0;
    println!("Iterating over a_n and b_n:");
    for i in 0..it_num_mixed {
        println!("#it{i}: a = {a} | b = {b}");
        let aux: f64 = b;
        a = it_a(a, x, i);
        b = it_b(b, a);
        eps_mixed = (b - aux).abs();
    }
    
    println!("eps_default: {eps_default}");
    println!("eps_mixed: {eps_mixed}");

    let eps_ratio: f64 = eps_default/eps_mixed;
    println!("Ratio default/mixed: {eps_ratio}")
}
