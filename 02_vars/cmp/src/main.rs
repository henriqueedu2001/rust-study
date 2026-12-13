use std::io;
use std::cmp::Ordering;

fn main() {
    let target = 7;
    
    loop {
        let mut guess = String::new();

        io::stdin().
            read_line(&mut guess).
            expect("Fail to read line");
    
        let guess: u32 = guess.trim().parse().expect("Please type a number!");
    
        println!("Your guess: {guess}\nTarget: {target}");
    
        match guess.cmp(&target) {
            Ordering::Less => println!("Verdict: Too small!"),
            Ordering::Greater => println!("Verdict: Too big!"),
            Ordering::Equal => {
                println!("Verdict: You win!");
                break;
            },
        }
    }

}