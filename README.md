# Rust CLI Guess Game 🎲

A simple command-line number guessing game written in Rust.

## About

This is a classic guessing game where the computer generates a random number between 1 and 10, and you have to guess it! The game provides feedback on whether your guess is too high or too low, and celebrates when you find the correct number.

## Features

- 🎯 Random number generation (1-10)
- 🔴 Colored feedback for incorrect guesses (red)
- 🟢 Colored success message when you win (green)
- 🔄 Continuous gameplay until you guess correctly
- ⚠️ Input validation for non-numeric entries

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (2024 edition)
- Cargo (comes with Rust)

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/your-username/Rust-Cli-Guessgame.git
   cd Rust-Cli-Guessgame
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

## Usage

Run the game with:

```bash
cargo run
```

Or execute the compiled binary:

```bash
./target/release/Rust-Cli-Guessgame
```

### Gameplay

1. The game will prompt you to enter a number between 1 and 10
2. Type your guess and press Enter
3. You'll receive feedback:
   - **Too small!** (in red) - Your guess is lower than the secret number
   - **Too big!** (in red) - Your guess is higher than the secret number
   - **You win!** (in green) - Congratulations, you guessed correctly!
4. Keep guessing until you find the secret number

## Dependencies

- [`rand`](https://crates.io/crates/rand) - Random number generation
- [`colored`](https://crates.io/crates/colored) - Terminal color output

## License

This project is open source and available under the MIT License.
