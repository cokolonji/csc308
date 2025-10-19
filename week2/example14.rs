fn main() {
    let x: () = {
        let y: i32 = 3;
        y + 2; // Ends with semicolon -> returns ()
    };
    println!("x = {}", x); // Output: 5
}