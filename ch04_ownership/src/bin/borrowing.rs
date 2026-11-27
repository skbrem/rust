fn main() {
    let message = String::from("hello");
    let len = calculate_length(&message); // Borrows message immutably

    println!("{message} has length {len}.");
}

fn calculate_length(s: &String) -> usize {
    s.len()
        // s goes out of scope, but 'message' stays intact
}
