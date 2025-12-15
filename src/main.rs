use rand::Rng;
use std::cmp::Ordering;
use std::io;
use colored::*;

fn main() {
    print!("Welcome to the guessing game \n");

    println!("==================================== \n");

    loop {
        println!("Enter in a numbers between 1 and 10 \n");

        let mut guess = String::new();
        let secret_number = rand::rng().random_range(1..10);
        io::stdin()
            .read_line(&mut guess)
            .expect("Please input a proper number");

        /* Parsing the string to an integer format */
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please input a valid number");
                continue;
            }
        };

        print!("Your guess is: {} \n", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => print!("{}", "Too small! \n".red()),
            Ordering::Greater => print!("{}", "Too big! \n".red()),
            Ordering::Equal => {
                print!("{}", "You win! \n".green());
                print!("The secret number is: {} \n", secret_number);
                print!("==================================== \n");
                break;
            }
        }
    }
}
