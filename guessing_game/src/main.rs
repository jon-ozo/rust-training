use std::io;
use std::cmp::Ordering;
use rand::prelude::*;

fn main() {
    println!("Welcome to the guessing game.");

    let secret_num = rand::rng().random_range(1..=100);

    println!("--------------------");
    
    loop {

        println!("Enter a number");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue
        };

        match guess.cmp(&secret_num) {
            Ordering::Less => println!("Too small."),
            Ordering::Greater => println!("Too big"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
