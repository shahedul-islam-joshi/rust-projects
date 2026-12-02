# Guessing Game (Rust)

A simple command-line number guessing game built in Rust, based on Chapter 2 of _The Rust Programming Language_ with added terminal colors.

## Features

- **Random Number Generation:** Picks a secret number between `1` and `100` using the `rand` crate.
- **Input Validation:** Continuously prompts for guesses and safely ignores non-numeric input without crashing.
- **Color-Coded Feedback:** Uses the `colored` crate to highlight hints in red (`Too small!`), yellow (`Too big!`), and green (`You win!`).

## Prerequisites

- [Rust & Cargo](https://rust-lang.org) installed on your system.

## How to Run

1. Navigate to the project folder:

   ```bash
   cd guessing_game
   ```

2. Build and run the game:

   ```bash
   cargo run
   ```

3. Type a number between `1` and `100` and press `Enter` until you find the secret number.

## Example Output

```text
Guess the number!
Please input your guess:
50
You guessed: 50
Too small!
Please input your guess:
75
You guessed: 75
Too big!
Please input your guess:
63
You guessed: 63
You win!
```

## Dependencies

- [`rand`](https://crates.io) — Generates the random secret number.
- [`colored`](https://crates.io) — Adds terminal text colors.
