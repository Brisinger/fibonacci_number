# Fibonacci Number Generator in Rust

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A simple Rust program that calculates the nth term in the Fibonacci sequence. The program takes a term number as input and returns the corresponding Fibonacci number.

## Features

- Calculates Fibonacci numbers up to the 47th term (due to 32-bit integer limits)
- Input validation for positive integers
- Efficient iterative implementation with O(n) time complexity and O(1) space complexity

## Prerequisites

- [Rust](https://www.rust-lang.org/) (latest stable version recommended)
- [mise](https://mise.jdx.dev/) (for managing Rust toolchain)

## Installation

### Using `mise` (Recommended)

1. Install the Rust toolchain using `mise`:
   ```bash
   mise install rust
   ```

2. Ensure the Rust toolchain is in your PATH:
   ```bash
   mise use -g rust@latest
   ```

### Manual Installation

If you prefer not to use `mise`, you can install Rust using [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Building and Running

1. Clone this repository:
   ```bash
   git clone https://github.com/yourusername/fibonacci_number.git
   cd fibonacci_number
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. Run the program:
   ```bash
   cargo run --release
   ```

4. When prompted, enter a term number (n) to get the nth Fibonacci number.

## Implementation Details

### Algorithm

The program uses an efficient iterative approach to calculate Fibonacci numbers:

1. For n = 0 or 1, returns n directly
2. For n > 1, iteratively calculates the Fibonacci number using constant space
3. Uses 32-bit unsigned integers (`u32`) for calculations

### Key Rust Concepts Used

1. **Pattern Matching**: Used for error handling when parsing user input
   ```rust
   let term: u32 = match input.trim().parse::<u32>() {
       Ok(num) => num,
       Err(_) => {
           println!("Please enter a valid Fibonacci term number!");
           return;
       }
   };
   ```

2. **Ownership and Borrowing**: The program leverages Rust's ownership system for memory safety

3. **Type Safety**: Strong typing ensures only valid numeric inputs are processed

4. **Error Handling**: Proper error handling for user input using `Result` and `expect`

5. **Iterators**: The `for` loop with range (`..=`) demonstrates Rust's iterator pattern

## Limitations

- Due to using `u32`, the maximum calculable Fibonacci number is the 47th term (2,971,215,073)
- Input is limited to non-negative integers

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
