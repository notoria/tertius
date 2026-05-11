#![no_std]

extern crate alloc;

#[cfg(feature = "num")]
extern crate num_bigint;
#[cfg(feature = "num")]
extern crate num_integer;
#[cfg(feature = "num")]
extern crate num_rational;
#[cfg(feature = "num")]
extern crate num_traits;
extern crate ordered_float;
#[cfg(feature = "rug")]
extern crate rug;
extern crate ryu;

mod ll;
#[macro_use]
mod macros;
pub mod float;
pub mod integer;
// pub mod number;
// pub mod rational;

pub use float::Flt;
pub use integer::Int;
// pub use number::{Error, Number};
// pub use rational::Rational;
