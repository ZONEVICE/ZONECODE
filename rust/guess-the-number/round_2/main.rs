fn main() {
    let mut input = String::new();
    let secret_number = 7; // i32.
    println!("Guess The Number (1-10)");
    loop {
        if input != "".to_string() {
            input.clear();
        }
        std::io::stdin()
            .read_line(&mut input)
            .expect("Could not register input.");
        let input_num: i32 = input.trim().parse().expect("The input is not a number.");
        if input_num == secret_number {
            println!("Winner!");
            break;
        } else {
            if input_num < secret_number {
                println!("Too low!");
            } else if input_num > secret_number {
                println!("Too high!");
            }
        }
    }
}
