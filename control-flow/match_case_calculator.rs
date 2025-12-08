use std::io;

fn main() {
    let mut input = String::new();

    // Get first number
    println!("Enter the first number:");
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let num1: f64 = input.trim().parse().expect("Please enter a valid number");
    input.clear();

    // Get second number
    println!("Enter the second number:");
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let num2: f64 = input.trim().parse().expect("Please enter a valid number");
    input.clear();

    // Get operation
    println!("Choose the operation (+, -, *, /):");
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let op = input.trim().chars().next().unwrap_or(' ');

    // Perform calculation using match
    match op {
        '+' => println!("The result is {}", num1 + num2),
        '-' => println!("The result is {}", num1 - num2),
        '*' => println!("The result is {}", num1 * num2),
        '/' => {
            if num2 == 0.0 {
                println!("Cannot divide by zero.");
            } else {
                println!("The result is {}", num1 / num2);
            }
        },
        _ => println!("Invalid operation."),
    }
}
