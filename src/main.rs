use core::f64;
use std::io;

fn main() {
    loop {
        println!("Welcome to my calculator!\nInput a first number:");
        let a = match get_number() {
            Some(n) => n,
            None => continue,
        };
        println!("Input a second number!");
        let b = match get_number() {
            Some(n) => n,
            None => continue,
        };
        println!("Which action do you want to perform? (+,-,*,/,^)");
        let mut act = String::new();
        io::stdin()
            .read_line(&mut act)
            .expect("Failed to read line");
        let c = match act.trim() {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => a / b,
            "^" => f64::powf(a, b),
            _ => continue,
        };

        println!("{} {} {} = {}", a, act.trim(), b, c);
        pause();
    }
}

fn pause() {
    let mut dummy = String::new();
    io::stdin().read_line(&mut dummy).expect("");
}

fn get_number() -> Option<f64> {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().parse::<f64>().ok()
}
