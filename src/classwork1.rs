use std::io;

fn main() {
    println!("Enter temperature in Celsius:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let celsius: f64 = input.trim().parse().unwrap();
    
    let fahrenheit = (celsius * 9.0 / 5.0) + 32.0;
    println!("{}°C = {:.1}°F", celsius, fahrenheit);
}