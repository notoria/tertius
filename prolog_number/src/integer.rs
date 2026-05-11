use alloc::string::String;
use core::fmt::{self, Debug, Display};
use core::ops::{Add, Div, Mul, Rem, Sub};
use core::ops::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};
use core::ops::{BitAnd, BitOr, BitXor};
use core::ops::{BitAndAssign, BitOrAssign, BitXorAssign};
use core::ops::{Neg, Not};
use core::ops::{Shl, Shr};
use core::ops::{ShlAssign, ShrAssign};
use core::str::FromStr;

use crate::ll;
use crate::ll::traits::*;

#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Int(pub(crate) ll::Int);

impl Debug for Int {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for Int {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Int {
    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn try_from_f32(f: f32) -> Result<Int, f32> {
        match ll::Int::from_f32(f) {
            Some(int) => Ok(Int(int)),
            None => Err(f),
        }
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn try_from_f64(f: f64) -> Result<Int, f64> {
        match ll::Int::from_f64(f) {
            Some(int) => Ok(Int(int)),
            None => Err(f),
        }
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn from_str_radix(string: &str, radix: u32) -> Result<Int, &str> {
        match ll::Int::from_str_radix(string, radix) {
            Ok(result) => Ok(Int(result)),
            Err(_) => Err(string),
        }
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn from_str_radix(string: &str, radix: u32) -> Result<Int, &str> {
        match ll::Int::from_str_radix(string, radix.try_into().unwrap()) {
            Ok(result) => Ok(Int(result)),
            Err(_) => Err(string),
        }
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn to_string_radix(&self, radix: u32) -> String {
        self.0.to_str_radix(radix)
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn to_string_radix(&self, radix: u32) -> String {
        self.0.to_string_radix(radix.try_into().unwrap())
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn bits(&self) -> u64 {
        self.0.bits()
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn bits(&self) -> u64 {
        self.0.significant_bits() as u64
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn bit(&self, bit: u64) -> bool {
        self.0.bit(bit)
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn bit(&self, bit: u64) -> bool {
        self.0.get_bit(bit.try_into().unwrap())
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        self.0.set_bit(bit, value)
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        let _ = self.0.set_bit(bit.try_into().unwrap(), value);
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn signum(&self) -> Int {
        Int(self.0.signum())
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn signum(&self) -> Int {
        Int(self.0.clone().signum())
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn abs(&self) -> Int {
        Int(self.0.abs())
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn abs(&self) -> Int {
        Int(self.0.clone().abs())
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn sqrt(&self) -> Option<Int> {
        if self.0.is_negative() { None } else { Some(Int(self.0.sqrt())) }
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn sqrt(&self) -> Option<Int> {
        if self.0.is_negative() {
            None
        } else {
            Some(Int(ll::Int::from(self.0.sqrt_ref())))
        }
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn root(&self, n: u32) -> Option<Int> {
        if !self.0.is_positive() && n % 2 == 0 {
            None
        } else {
            Some(Int(self.0.nth_root(n)))
        }
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn root(&self, n: u32) -> Option<Int> {
        if !self.0.is_positive() && n % 2 == 0 {
            None
        } else {
            Some(Int(ll::Int::from(self.0.root(n))))
        }
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn gcd(&self, other: &Int) -> Int {
        Int(self.0.gcd(&other.0))
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn gcd(&self, other: &Int) -> Int {
        Int(ll::Int::from(self.0.gcd_ref(&other.0)))
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn lcm(&self, other: &Int) -> Int {
        Int(self.0.lcm(&other.0))
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn lcm(&self, other: &Int) -> Int {
        Int(ll::Int::from(self.0.lcm_ref(&other.0)))
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn is_negative(&self) -> bool {
        self.0.is_negative()
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn is_positive(&self) -> bool {
        self.0.is_positive()
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn is_one(&self) -> bool {
        self.0.is_one()
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn is_even(&self) -> bool {
        self.0.is_even()
    }

    #[cfg(any(feature = "num", feature = "rug"))]
    #[inline]
    pub fn is_odd(&self) -> bool {
        self.0.is_odd()
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn div_rem(&self, other: &Int) -> (Int, Int) {
        let (q, r) = num_integer::div_rem(self.0.clone(), other.0.clone());
        (Int(q), Int(r))
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn div_rem(&self, other: &Int) -> (Int, Int) {
        let (q, r) = <(ll::Int, ll::Int)>::from(self.0.div_rem_ref(&other.0));
        (Int(q), Int(r))
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn div_rem_ceil(&self, other: &Int) -> (Int, Int) {
        let (mut q, mut r) =
            num_integer::div_mod_floor(self.0.clone(), other.0.clone());
        if !r.is_zero() {
            q += ll::Int::one();
            r -= &other.0;
        }
        (Int(q), Int(r))
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn div_rem_ceil(&self, other: &Int) -> (Int, Int) {
        let (q, r) =
            <(ll::Int, ll::Int)>::from(self.0.div_rem_ceil_ref(&other.0));
        (Int(q), Int(r))
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn div_rem_floor(&self, other: &Int) -> (Int, Int) {
        let (q, r) =
            num_integer::div_mod_floor(self.0.clone(), other.0.clone());
        (Int(q), Int(r))
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn div_rem_floor(&self, other: &Int) -> (Int, Int) {
        let (q, r) =
            <(ll::Int, ll::Int)>::from(self.0.div_rem_floor_ref(&other.0));
        (Int(q), Int(r))
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn pow(self, exponent: u32) -> Int {
        Int(self.0.pow(exponent))
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn pow(self, exponent: u32) -> Int {
        Int(self.0.pow(exponent))
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn trailing_zeros(&self) -> Option<u64> {
        if self.0.is_positive() { self.0.trailing_zeros() } else { None }
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn trailing_zeros(&self) -> Option<u64> {
        if self.0.is_positive() {
            Some(self.0.find_ones(0).unwrap() as u64)
        } else {
            None
        }
    }

    #[cfg(feature = "num")]
    #[inline]
    pub fn count_ones(&self) -> Option<u64> {
        if !self.0.is_negative() {
            Some(self.0.magnitude().count_ones())
        } else {
            None
        }
    }

    #[cfg(feature = "rug")]
    #[inline]
    pub fn count_ones(&self) -> Option<u64> {
        match self.0.count_ones() {
            Some(count) => Some(count as u64),
            None => None,
        }
    }
}

impl FromStr for Int {
    type Err = ();

    #[inline]
    fn from_str(s: &str) -> Result<Int, ()> {
        match s.parse::<ll::Int>() {
            Ok(n) => Ok(Int(n)),
            Err(_) => Err(()),
        }
    }
}

impl_from_all!(Int, ll::Int, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
impl_try_from_all!(Int, i8:i8 i16:i16 i32:i32 i64:i64 isize:isize);
impl_try_from_all!(Int, u8:u8 u16:u16 u32:u32 u64:u64 usize:usize);

impl_to_all!(Int, to_i8:i8 to_i16:i16 to_i32:i32 to_i64:i64 to_isize:isize);
impl_to_all!(Int, to_u8:u8 to_u16:u16 to_u32:u32 to_u64:u64 to_usize:usize);
//#[cfg(feature = "num")]
//impl_to_all!(Int, to_f32:f32 to_f64:f64);
#[cfg(feature = "num")]
impl Int {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        self.0.to_f32()
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        self.0.to_f64()
    }
}

#[cfg(feature = "rug")]
impl Int {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        Some(self.0.to_f32())
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(self.0.to_f64())
    }
}

// impl_partial_eq!(Int, u8);
// pri_impl_partial_eq!(u8, Int);

impl Neg for Int {
    type Output = Int;

    #[inline]
    fn neg(self) -> Int {
        Int(-self.0)
    }
}

impl Neg for &Int {
    type Output = Int;

    #[inline]
    fn neg(self) -> Int {
        Int(-self.0.clone())
    }
}

impl Not for Int {
    type Output = Int;

    #[inline]
    fn not(self) -> Int {
        Int(!self.0)
    }
}

impl Not for &Int {
    type Output = Int;

    #[inline]
    fn not(self) -> Int {
        Int(!self.0.clone())
    }
}

/* Interesting, less macros, but less control.
impl<T> Add<T> for Int
where
    T: Add<Int, Output = Int>,
{
    type Output = Int;

    fn add(self, rhs: T) -> Int {
        Int(self.0 + rhs)
    }
}
// */

/* This is possible anyway.
impl<T> Add<Int> for T
where
    Int: Add<T, Output = Int>,
{
    type Output = Int;

    fn add(self, rhs: Int) -> Int {
        Int(self + rhs.0)
    }
}
// */

impl_trait_method_op_out_val_val!(Int, Add, add, +, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Add, add, +, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Add, add, +, Int, Int, Int);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, Int, Int);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, Int, Int);

impl_trait_method_op_out_val_val!(Int, Sub, sub, -, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Sub, sub, -, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Sub, sub, -, Int, Int, Int);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, Int, Int);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, Int, Int);

impl_trait_method_op_out_val_val!(Int, Mul, mul, *, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Mul, mul, *, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Mul, mul, *, Int, Int, Int);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, Int, Int);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, Int, Int);

impl_trait_method_op_out_val_val!(Int, Div, div, /, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Div, div, /, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Div, div, /, Int, Int, Int);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, Int, Int);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, Int, Int);

impl_trait_method_op_out_val_val!(Int, Rem, rem, %, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Rem, rem, %, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Rem, rem, %, Int, Int, Int);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, Int, Int);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, Int, Int);

impl_trait_method_op_out_val_val!(Int, BitAnd, bitand, &, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, BitAnd, bitand, &, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, BitAnd, bitand, &, Int, Int, Int);

impl_trait_method_op_val_val!(BitAndAssign, bitand_assign, &=, Int, Int);
impl_trait_method_op_ref_val!(BitAndAssign, bitand_assign, &=, Int, Int);

impl_trait_method_op_out_val_val!(Int, BitOr, bitor, |, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, BitOr, bitor, |, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, BitOr, bitor, |, Int, Int, Int);

impl_trait_method_op_val_val!(BitOrAssign, bitor_assign, |=, Int, Int);
impl_trait_method_op_ref_val!(BitOrAssign, bitor_assign, |=, Int, Int);

impl_trait_method_op_out_val_val!(Int, BitXor, bitxor, ^, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, BitXor, bitxor, ^, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, BitXor, bitxor, ^, Int, Int, Int);

impl_trait_method_op_val_val!(BitXorAssign, bitxor_assign, ^=, Int, Int);
impl_trait_method_op_ref_val!(BitXorAssign, bitxor_assign, ^=, Int, Int);

/*
impl_trait_method_op_out_val_val!(Int, Shl, shl, <<, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Shl, shl, <<, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Shl, shl, <<, Int, Int, Int);

impl_trait_method_op_val_val!(ShlAssign, shl_assign, <<=, Int, Int);
impl_trait_method_op_ref_val!(ShlAssign, shl_assign, <<=, Int, Int);

impl_trait_method_op_out_val_val!(Int, Shr, shr, >>, Int, Int, Int);
impl_trait_method_op_out_ref_val!(Int, Shr, shr, >>, Int, Int, Int);
impl_trait_method_op_out_val_ref!(Int, Shr, shr, >>, Int, Int, Int);

impl_trait_method_op_val_val!(ShrAssign, shr_assign, >>=, Int, Int);
impl_trait_method_op_ref_val!(ShrAssign, shr_assign, >>=, Int, Int);
// */

pri_impl_trait_method_op_out_val_val!(Int, Shl, shl, <<, Int, usize, Int);
pri_impl_trait_method_op_out_ref_val!(Int, Shl, shl, <<, Int, usize, Int);
//pri_impl_trait_method_op_out_val_ref!(Int, Shl, shl, <<, Int, usize, Int);

pri_impl_trait_method_op_val_val!(ShlAssign, shl_assign, <<=, usize, Int);
pri_impl_trait_method_op_ref_val!(ShlAssign, shl_assign, <<=, usize, Int);

pri_impl_trait_method_op_out_val_val!(Int, Shr, shr, >>, Int, usize, Int);
pri_impl_trait_method_op_out_ref_val!(Int, Shr, shr, >>, Int, usize, Int);
//pri_impl_trait_method_op_out_val_ref!(Int, Shr, shr, >>, Int, usize, Int);

pri_impl_trait_method_op_val_val!(ShrAssign, shr_assign, >>=, usize, Int);
pri_impl_trait_method_op_ref_val!(ShrAssign, shr_assign, >>=, usize, Int);

// Rust Primitives

pri_impl_trait_method_op_out_all!(Int, Add, add, +, Int, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(AddAssign, add_assign, +=, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Int, Sub, sub, -, Int, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(SubAssign, sub_assign, -=, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Int, Mul, mul, *, Int, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(MulAssign, mul_assign, *=, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Int, Div, div, /, Int, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(DivAssign, div_assign, /=, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Int, Rem, rem, %, Int, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(RemAssign, rem_assign, %=, Int, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
