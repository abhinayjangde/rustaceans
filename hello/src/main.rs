use std::io;

fn main() {
    println!("enter your age: ");
    let mut age = String::new();

    io::stdin().read_line(&mut age).expect("Failed to read line");
    
    println!("your age is: {}", age);
}
