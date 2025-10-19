use std::io;

fn main() {
    println!("Smart Energy Company Billing Calculator");
    
   
    println!("Enter energy consumption (kWh):");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let usage: f64 = input.trim().parse().unwrap();
    
   
    let rate = if usage > 200.0 {
        30.0  
    } else if usage > 100.0 {
        25.0  
    } else {
        20.0  
    };
    

    let total_bill = usage * rate;
    

    println!("Energy used: {} kWh", usage);
    println!("Rate: ₦{} per kWh", rate);
    println!("Total bill: ₦{:.2}", total_bill);
}