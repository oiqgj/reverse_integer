// Given a signed 32-bit integer x, return x with its digits reversed. If reversing x causes the value to go outside the signed 32-bit integer range [-231, 231 - 1], then return 0.

// Assume the environment does not allow you to store 64-bit integers (signed or unsigned).

fn main() {
    println!("{}", reverse(-123));
    println!("{}", reverse(123));
    println!("{}", reverse(120));
    println!("{}", reverse(1534236469));
    println!("{}", reverse(-1534236469));
}

fn reverse(mut x: i32) -> i32 {
    let mut rev: i32 = 0;

    while x.abs() > 0 {
        rev = rev
            .checked_mul(10)
            .and_then(|r| r.checked_add(x % 10))
            .unwrap_or_default();
        x /= 10;
    }

    rev
}
