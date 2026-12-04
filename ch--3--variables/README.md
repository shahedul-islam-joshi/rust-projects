# Rust Basics Practice

A collection of foundational Rust practice exercises covering variables, data types, functions, and control flow.

## Topics Covered

### 1. Variables & Shadowing

- **Mutability:** Using `let mut` to create mutable variables.
- **Shadowing:** Re-declaring a variable with the same name (`let x`) to change its value or data type (`i32` to `&str`).

### 2. Data Types

- **Scalar Types:**
  - **Integers:** Signed (`i32`) and unsigned (`u8`) integers represented in decimal (`98_2222`), hexadecimal (`0xff`), octal (`0o77`), binary (`0b1111_0000`), and byte (`b'A'`) literals.
  - **Floating-Point:** `f64` and `f32` decimal numbers.
  - **Booleans:** `bool` values (`true` and `false`).
  - **Characters:** `char` values supporting single ASCII characters, symbols, and Unicode emojis (`'🐱'`).
- **Arithmetic Operations:** Addition (`+`), subtraction (`-`), multiplication (`*`), division (`/`), and remainder (`%`).
- **Compound Types:**
  - **Tuples:** Grouping values of different types, destructuring tuples, and accessing elements by index (`tup.1`).
  - **Arrays:** Fixed-length lists of the same type, indexing (`error_code[1]`), and initializing repeated values (`[0; 8]`).

### 3. Functions

- Defining and calling functions (`my_function`).
- Passing typed parameters (`x: i32, y: i32`).
- Returning values using explicit return types (`-> i32`) and the `return` keyword.

### 4. Control Flow

- **Conditional Statements:** Using `if`, `else if`, and `else` blocks to branch logic.
- **`if` in a `let` Statement:** Evaluating `if` as an expression to assign values conditionally.
- **Loops:**
  - **`loop`:** Infinite loops controlled with `break` and returning values directly from a loop expression.
  - **`while`:** Conditional looping for countdown logic.

## How to Run

> **Note:** Because Rust only allows one `fn main()` entry point per binary file, comment out the other `fn main()` blocks in `src/main.rs` before running a specific section.

1. Ensure Rust and Cargo are installed on your machine.
2. Navigate to the project directory in your terminal.
3. Run the active `main` function:
   ```bash
   cargo run
   ```
