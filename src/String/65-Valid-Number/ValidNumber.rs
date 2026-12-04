
use std::io;

fn is_number(s: &str) -> bool {
    let bytes = s.as_bytes();

    let mut num = false;
    let mut exp = false;
    let mut dot = false;

    for i in 0..bytes.len() {
        let c = bytes[i];

        if c.is_ascii_digit() {
            num = true;
        } else if c == b'+' || c == b'-' {
            if i != 0 && bytes[i - 1] != b'e' && bytes[i - 1] != b'E' {
                return false;
            }
            num = false;
        } else if c == b'.' {
            if dot || exp {
                return false;
            }
            dot = true;
        } else if c == b'e' || c == b'E' {
            if exp || !num {
                return false;
            }
            exp = true;
            num = false;
        } else {
            return false;
        }
    }

    num
}

fn main() {
    let mut s = String::new();

    println!("Enter a number:");

    io::stdin()
        .read_line(&mut s)
        .expect("Failed to read input");

    let s = s.trim();

    if is_number(s) {
        println!("Valid Number");
    } else {
        println!("Invalid Number");
    }
}
