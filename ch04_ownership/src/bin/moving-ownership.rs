fn main() {
    let message = String::from("hello");
    let len = takes_and_give_length(message); // Ownership moves into the function

    println!("length was {len}");
}

fn takes_and_give_length(s: String) -> usize {
    s.len()
        // s is dropped here, freeing the heap memory
}
