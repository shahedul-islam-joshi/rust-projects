fn main() {
    variables_and_shadowing();
    scalar_data_types();
    compound_data_types();
    greet();

    let result = add_numbers(11, 22);
    println!("The sum is: {}", result);
}

fn variables_and_shadowing() {
    let mut x = 5;
    println!("The value of x is: {}", x);

    // Shadowing x with a new type
    let x: &str = "Six";
    println!("The value of x is: {}", x);
}

fn scalar_data_types() {
    // Integers
    let _decimal: i32 = 98_222;
    let _hex: i32 = 0xff;
    let _octal: i32 = 0o77;
    let _binary: i32 = 0b1111_0000;
    let _byte: u8 = b'A';
    let _max_u8: u8 = 255;

    // Floating-point numbers
    let _float_64: f64 = 2.0;
    let _float_32: f32 = 3.0;

    // Arithmetic operations
    let _sum: i32 = 5 + 10;
    let _difference: f64 = 95.3 - 4.3;
    let _product: i32 = 4 * 30;
    let _quotient: f64 = 56.7 / 37.2;
    let _remainder: i32 = 43 % 5;

    // Booleans
    let _is_true: bool = true;
    let _is_false: bool = false;

    // Characters
    let _letter: char = 'z';
    let _symbol: char = '$';
    let _cat_emoji: char = '🐱';
}

fn compound_data_types() {
    // Tuples
    let tup = ("Let's get rusty", 1_000_000);
    let (_channel, _sub_count) = tup;
    let _sub_count_direct = tup.1;

    // Arrays
    let error_codes =;
    let _not_found = error_codes[1];

    let _bytes = [0; 8];
}

fn greet() {
    println!("This is another function!");
}

fn add_numbers(x: i32, y: i32) -> i32 {
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
    x + y
}
