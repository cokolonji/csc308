fn main() {
    let x: i32 = {
        let y: i32 = 3;
        y + 2 // No semicolon - this value is returned from the block
    };
    println!("x = {}", x); // Output: 5
}