fn main() {
    // control flow loops

    let mut counter = 0;

    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter;
        }
        println!("Again!");
        //break;
    };
    println!("The result is: {}", result);
}
