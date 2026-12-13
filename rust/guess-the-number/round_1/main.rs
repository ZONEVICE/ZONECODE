fn main() {
    let mut input = String::new();
    println!("Guess The Number (1-10)");
    std::io::stdin().read_line(&mut input).expect("Could not register input.");
    let secret_number: i32 = 4;
    if input.trim().parse::<i32>().expect("Could not convert to number.") == secret_number {
        println!("Winner!");
    } else {
        println!("Loser!");
    }
}
