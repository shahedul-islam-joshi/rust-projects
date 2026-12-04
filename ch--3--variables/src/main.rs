/*
fn main() {
    let mut x = 5;
    println!("The value of x is: {}", x);

    let x: &str = "Six";
    println!("The value of x is: {}", x);
}

// datatype
fn mai_n() {
    // integer

    let a: i32 = 98_2222; // Decimal
    let b: i32 = 0xff; // Hex
    let c: i32 = 0o77; // Octal
    let d: i32 = 0b1111_0000; //  onlyBinary
    let e: u8 = b'A'; // Byte (u)
    let f: u8 = 255;

    // floating point numbers

    let f: f64 = 2.0;
    let g: f32 = 3.0;

    //addition
    let sum: i32 = 5 + 10;

    //subtraction
    let difference: f64 = 95.3 - 4.3;

    //multiplication
    let product: i32 = 4 * 30;

    //division
    let quotient: f64 = 56.7 / 37.2;

    //remainder
    let remainder: i32 = 43 % 5;

    //Bolleans
    let t: bool = true;
    let f: bool = false;

    //Character
    let c: char = 'z';
    let z: char = '$';
    let heart_eyed_cat: char = '🐱';
}

fn mai__n() {
    // Compound type
    let tup = ("Let get rusry", 1000000);
    let (channel, sub_count) = tup;
    let sub_count = tup.1;

    let error_code = [200, 404, 500];
    let not_found = error_code[1];

    let byte = [0; 8];
}



fn mai___n() {
    my_function();
}

fn my_function() {
    println!("This is another function!");
}
*/

fn main() {
    let result = my_function(11, 22);
    println!("The sum is: {}", result);
}

fn my_function(x: i32, y: i32) -> i32 {
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
    let sum = x + y;
    return sum;
}
