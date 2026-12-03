use std::io::{self, Write};
use std::cmp::Ordering;

use rand::prelude::*;

fn main() {
    println!("Guess the Number!");
    let secret = rand::rng().random_range(1..=100);
    // println!("Secret Number = {secret}");

    loop {
        let mut guess = String::new();
        print!("Your guess? ");
        io::stdout()
            .flush()
            .expect("Failed to flush!");
        io::stdin()
            // read_line appends to the end of the string
            .read_line(&mut guess)
            .expect("Failed to read line!"); 
            // expect returns the number of bytes read in case of <Ok>

        let guess: u32 = match guess.trim().parse(){ 
            Ok(num) => num,
            Err(_) => continue,
        };

        // println!("You guessed: {guess}");

        // Comparing the numbers
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }
}
