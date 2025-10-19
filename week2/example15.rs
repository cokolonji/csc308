let name = String::from("George");
// 'name' owns the String value

let x = string::from("Hello");
let y = x; // ownership moves to y
// println!("{}", x); Error! x no longer owns the data

let x = String::from("Hello");
let y = x; // ownership moves to y
// println!("{}", x); Error! x no longer owns the data

{
    let name = String::from("Rust");
    // 'name' is valid here
}

// 'name' is dropped here automatically