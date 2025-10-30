use std::io::stdin;

fn main() {
    println!("Enter a Fibonacci term number: ");

    let mut input = String::new();
    stdin().read_line(&mut input).expect("Failed to read line");

    let term: u32 = match input.trim().parse::<u32>() {
        Ok(num) => num,
        Err(_) => {
            println!("Please enter a valid Fibonacci term number!");
            return;
        }
    };

    // get the fibonacci number at the specified term number position
    let fib_number = fibonacci(term);

    println!(
        "The Fibonacci number at position {} in the Fibonacci sequence is {}",
        term, fib_number
    );
}

fn fibonacci(n: u32) -> u32 {
    if n <= 1 {
        return n;
    }

    let mut prev: u32 = 0;
    let mut curr: u32 = 1;

    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    curr
}
