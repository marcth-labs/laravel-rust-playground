use rand::RngExt;
use std::cmp::Ordering;
use std::io;

fn main() {
    // Can also use top-level helper function, rand::random_range(1..=100);
    // @link https://docs.rs/rand/latest/rand/fn.random_range.html
    let mut rng = rand::rng();
    let secret_number = rng.random_range(1..=100);

    println!("Guess the number!");
    //println!("The secret number is: {}", secret_number);

    loop {
        println!("Please input your guess:");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {}", guess);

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
