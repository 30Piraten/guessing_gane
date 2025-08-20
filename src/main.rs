use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    // random number generator
    let secret_number = rand::thread_rng().gen_range(1..=100);

    // loop through game on failed attempt
    loop {
        println!("Please input your guess");

        // ::new() is an associated function
        // of the string type. The new() creates
        // a new, empty string
        let mut guess = String::new();

        // user input
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // convert guess string to number type
        // and handle invalid input
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        // compare
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
