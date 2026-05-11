extern crate prolog_integer;

use prolog_integer::Int;

#[test]
fn from_str_radix() {
    let integer = Int::from_str_radix("a", 16);
    assert_eq!(integer, Ok(Int::from(10)))
}

#[test]
fn to_string_radix() {
    let integer = Int::from(10);
    assert_eq!(integer.to_string_radix(16), "a".to_owned())
}

#[test]
fn bits() {
    let integer = Int::from(16);
    assert_eq!(integer.bits(), 5)
}

#[test]
fn signum() {
    let integer = Int::from(-1);
    assert_eq!(integer.signum(), integer);
    let integer = Int::from(0);
    assert_eq!(integer.signum(), integer);
    let integer = Int::from(1);
    assert_eq!(integer.signum(), integer);
}

#[test]
fn abs() {
    let integer = Int::from(-1);
    assert_eq!(integer.abs(), Int::from(1));
}

#[test]
fn sqrt() {
    let integer = Int::from(16);
    assert_eq!(integer.sqrt(), Int::from(4));
}

#[test]
fn gcd() {
    let integer = Int::from(15);
    assert_eq!(integer.gcd(&Int::from(21)), Int::from(3));
}

#[test]
fn lcm() {
    let integer = Int::from(15);
    assert_eq!(integer.lcm(&Int::from(21)), Int::from(105));
}

#[test]
fn is_even() {
    let integer = Int::from(0);
    assert!(integer.is_even());
    let integer = Int::from(1);
    assert!(!integer.is_even());
}

#[test]
fn is_odd() {
    let integer = Int::from(1);
    assert!(integer.is_odd());
    let integer = Int::from(0);
    assert!(!integer.is_odd());
}

#[test]
fn div_rem() {
    let a = Int::from(12);
    let b = Int::from(5);
    assert_eq!(a.div_rem(&b), (Int::from(2), Int::from(2)));
    let a = Int::from(-12);
    let b = Int::from(5);
    assert_eq!(a.div_rem(&b), (Int::from(-2), Int::from(-2)));
    let a = Int::from(12);
    let b = Int::from(-5);
    assert_eq!(a.div_rem(&b), (Int::from(-2), Int::from(2)));
    let a = Int::from(-12);
    let b = Int::from(-5);
    assert_eq!(a.div_rem(&b), (Int::from(2), Int::from(-2)));
}

#[test]
fn div_rem_floor() {
    let a = Int::from(12);
    let b = Int::from(5);
    assert_eq!(a.div_rem_floor(&b), (Int::from(2), Int::from(2)));
    let a = Int::from(-12);
    let b = Int::from(5);
    assert_eq!(a.div_rem_floor(&b), (Int::from(-3), Int::from(3)));
    let a = Int::from(12);
    let b = Int::from(-5);
    assert_eq!(a.div_rem_floor(&b), (Int::from(-3), Int::from(-3)));
    let a = Int::from(-12);
    let b = Int::from(-5);
    assert_eq!(a.div_rem_floor(&b), (Int::from(2), Int::from(-2)));
}

#[test]
fn pow() {
    let integer = Int::from(2);
    let integer = integer.pow(31);
    assert_eq!(integer, Int::from((1 << 31) as u32));
    let integer = Int::from(-2);
    let integer = integer.pow(29);
    assert_eq!(integer, Int::from(-(1 << 29) as i32));
}

#[test]
fn from_str() {
    let integer = "12".parse::<Int>();
    assert_eq!(integer, Ok(Int::from(12)))
}

#[test]
fn add() {
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(a + b, Int::from(5));
    let a = Int::from(-2);
    let b = Int::from(-3);
    assert_eq!(a + b, Int::from(-5));
}

#[test]
fn sub() {
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(a - b, Int::from(-1));
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(b - a, Int::from(1));
}

#[test]
fn mul() {
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(a * b, Int::from(6));
    let a = Int::from(-2);
    let b = Int::from(-3);
    assert_eq!(a * b, Int::from(6));
}

#[test]
fn div() {
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(a / b, Int::from(0));
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(b / a, Int::from(1));
    let a = Int::from(-2);
    let b = Int::from(3);
    assert_eq!(a / b, Int::from(0));
    let a = Int::from(-2);
    let b = Int::from(3);
    assert_eq!(b / a, Int::from(-1));
}

#[test]
fn rem() {
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(a % b, Int::from(2));
    let a = Int::from(2);
    let b = Int::from(3);
    assert_eq!(b % a, Int::from(1));
    let a = Int::from(-2);
    let b = Int::from(3);
    assert_eq!(a % b, Int::from(-2));
    let a = Int::from(-2);
    let b = Int::from(3);
    assert_eq!(b % a, Int::from(1));
    let a = Int::from(2);
    let b = Int::from(-3);
    assert_eq!(a % b, Int::from(2));
    let a = Int::from(2);
    let b = Int::from(-3);
    assert_eq!(b % a, Int::from(-1));
}
