use std::io;

fn main() {
    println!("Smart Café Billing System");
    
    
    println!("Enter bill amount (₦):");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let bill: f64 = input.trim().parse().unwrap();
    
    
    let discount = if bill > 10000.0 {
        0.15  
    } else if bill > 5000.0 {
        0.10  
    } else {
        0.0   
    };
    

    let discount_amount = bill * discount;
    let final_amount = bill - discount_amount;
    
    // Display results
    println!("Original bill: ₦{:.2}", bill);
    println!("Discount: {}%", discount * 100.0);
    println!("Discount amount: ₦{:.2}", discount_amount);
    println!("Final amount: ₦{:.2}", final_amount);
}