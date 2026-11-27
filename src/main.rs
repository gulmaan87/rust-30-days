use std::io;

fn main() {
    println!("===== RUST CALCULATOR =====");
    println!("Enter first number:");

    let mut num1 = String::new();

    io::stdin()
        .read_line(&mut num1)
        .expect("Failed to read input");

    let num1: f64 = num1.trim().parse().expect("Invalid number");

    println!("Enter second number:");

    let mut num2 = String::new();

    io::stdin()
        .read_line(&mut num2)
        .expect("Failed to read input");

    let num2: f64 = num2.trim().parse().expect("Invalid number");

    println!("Enter operator (+, -, *, /):");

    let mut operator = String::new();

    io::stdin()
        .read_line(&mut operator)
        .expect("Failed to read input");

    let operator = operator.trim();

    let result = match operator {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" if num2 != 0.0 => num1 / num2,

       "/" => {
        println!("Error: Cannot divide by zero!");
        return;
    }
        _ => {
            println!("Invalid operator");
            return;
        }
    };

    println!("Result: {}", result);
}
