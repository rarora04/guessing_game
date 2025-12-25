use std::io;
use std::cmp::Ordering;
use rand::Rng; // Rng is a trait that defined methods that random number generators implement

fn main() {
    println!("Guess the number!");

    // Calls the rand::thread_rng function; gen_range is defined by the Rng trait that was added
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        // Creates a mutable variable called guess which is bound to a new instance of String
        let mut guess = String::new();

        // stdin function from io
        io::stdin()
            .read_line(&mut guess) // read_line method on a stdin handle and APPENDS it to guess
            .expect("Failed to read line");

        // You can shadow the value of guess with the previous value
        let guess : u32 = guess.trim().parse().expect("Please type a number!"); // unsigned 32 bit
        
        println!("You guessed: {guess}");

        // Want to compare guess TO secret_number
        match guess.cmp(&secret_number) { // Use match expression to determine what to do next
            // Matches to the different variants of Ordering
            Ordering::Less => println!("Too small!"),  // guess is LESS than what we're comparing to
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}