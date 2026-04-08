extern crate rand;

use std::cmp::Ordering;
use std::io;

fn game_loop(n: u32) {
    loop {
        println!("Make a guess.");

        // Get user input
        let mut guess = String::new();

        match io::stdin().read_line(&mut guess) {
            Ok(_) => 1,
            Err(_) => break,
        };

        // Input string parse
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // Check guess
        match guess.cmp(&n) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}

fn main() {
    println!("Guess the number!");

    let n: u32 = rand::random_range(1..=100);

    game_loop(n);
}
