fn it_fib(n: i32) -> i32 {
    let mut fib_curr_result: i32 = 1;
    let mut fib_prev_result: i32 = 0;
    
    let mut index = 1;

    while index < n {
        let fib_aux: i32;
        fib_aux = fib_prev_result;

        fib_prev_result = fib_curr_result;
        fib_curr_result = fib_aux + fib_curr_result;

        index = index + 1;
    }

    return fib_curr_result
}

fn rec_fib(n: i32) -> i32 {
    let fib_result: i32;

    if n <= 2 {
        fib_result = 1;
    } else {
        fib_result = rec_fib(n - 1) + rec_fib(n - 2);
    }

    return fib_result
}

fn print_fib(n: i32) {
    let mut index = 1;

    while index < n + 1 {
        let it_fib_result = it_fib(index);
        let rec_fib_result = rec_fib(index);
        println!("fib({index}): {it_fib_result} (it) | {rec_fib_result} (rec)");
        index = index + 1;
    }
}

fn main() {
    print_fib(10);
}
