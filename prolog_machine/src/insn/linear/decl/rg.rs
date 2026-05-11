use crate::arity;

pub type Raw = u16;

pub const BITS: u32 = Raw::BITS;

pub mod tag {
    pub const BITS: u32 = 1;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        X,
        Y,
    }
}

pub use Tag::*;
pub use tag::Tag;

// Rg: |Tag:1|Value:15|

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rg(Raw);

impl Rg {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == X as Raw => X,
            tag if tag == Y as Raw => Y,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn value(&self) -> Raw {
        self.0 >> tag::BITS
    }

    pub fn into_raw(self) -> Raw {
        self.0
    }
}

use core::fmt;
impl fmt::Debug for Rg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.tag(), self.value()) {
            (X, i) => {
                debug_assert_eq!(i >> arity::BITS, 0);
                let i = unsafe { arity::from_raw(i as arity::Raw) };
                f.debug_tuple("X").field(&*i).finish()
            }
            (Y, i) => f.debug_tuple("Y").field(&i).finish(),
        }
    }
}

pub unsafe fn from_raw(raw: Raw) -> Rg {
    Rg(raw)
}

pub fn x(i: usize) -> Rg {
    debug_assert_eq!(i >> (self::BITS - tag::BITS), 0);
    debug_assert_eq!(i >> arity::BITS, 0);
    debug_assert!(i <= arity::MAX as usize);
    let value = i as Raw;
    unsafe { self::from_raw(X as Raw | value << tag::BITS) }
}

pub fn y(i: usize) -> Rg {
    debug_assert_eq!(i >> (self::BITS - tag::BITS), 0);
    let value = i as Raw;
    unsafe { self::from_raw(Y as Raw | value << tag::BITS) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::BITS <= Raw::BITS);
        assert!(tag::BITS + arity::BITS <= self::BITS);
    }
}
