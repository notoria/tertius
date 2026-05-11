use super::Raw;
use super::addr;
use crate::arity;

pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;

pub const SIZE: u32 = (self::BITS - arity::BITS) / 4;

pub mod tag {
    pub const BITS: u32 = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Term,
        Cons,
        Strs,
    }
}

pub use Tag::*;
pub use tag::Tag;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Term as Raw => Term,
            tag if tag == Cons as Raw => Cons,
            tag if tag == Strs as Raw => Strs,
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

pub unsafe fn from_raw(raw: Raw) -> Insn {
    Insn(raw)
}

pub fn term(
    n: crate::Arity,
    v: addr::Raw,
    c: addr::Raw,
    l: addr::Raw,
    s: addr::Raw,
) -> Insn {
    assert_eq!(v >> self::SIZE, 0);
    assert_eq!(c >> self::SIZE, 0);
    assert_eq!(l >> self::SIZE, 0);
    assert_eq!(s >> self::SIZE, 0);
    let mut value = 0;
    value = s as Raw | value << self::SIZE;
    value = l as Raw | value << self::SIZE;
    value = c as Raw | value << self::SIZE;
    value = v as Raw | value << self::SIZE;
    value = *n as Raw | value << arity::BITS;
    Insn(Term as Raw | value << tag::BITS)
}

pub fn cons(n: crate::Arity, table: Raw) -> Insn {
    assert_eq!(table >> (self::BITS - arity::BITS), 0);
    let mut value = 0;
    value = table as Raw | value << (self::BITS - arity::BITS);
    value = *n as Raw | value << arity::BITS;
    Insn(Cons as Raw | value << tag::BITS)
}

pub fn strs(n: crate::Arity, table: Raw) -> Insn {
    assert_eq!(table >> (self::BITS - arity::BITS), 0);
    let mut value = 0;
    value = table as Raw | value << (self::BITS - arity::BITS);
    value = *n as Raw | value << arity::BITS;
    Insn(Strs as Raw | value << tag::BITS)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::arity;
    use super::{BITS, SIZE};
    use super::{Cons, Strs, Term};
    use crate::Machine;
    use crate::debug::P;

    impl Debug for P<&Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let mut data = self.1.value();
            let n = (data & ((1 << arity::BITS) - 1)) as usize;
            data >>= arity::BITS;
            match tag {
                Term => {
                    let v = (data & ((1 << self::SIZE) - 1)) as usize;
                    data >>= self::SIZE;
                    let c = (data & ((1 << self::SIZE) - 1)) as usize;
                    data >>= self::SIZE;
                    let l = (data & ((1 << self::SIZE) - 1)) as usize;
                    data >>= self::SIZE;
                    let s = (data & ((1 << self::SIZE) - 1)) as usize;
                    data >>= self::SIZE;
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("Term")
                        .field(&n)
                        .field(&v)
                        .field(&c)
                        .field(&l)
                        .field(&s)
                        .finish()
                }
                Cons => {
                    assert_eq!(data >> (self::BITS - arity::BITS), 0);
                    let idx = data as usize;
                    f.debug_tuple("Cons")
                        .field(&n)
                        .field(&P(self.0, &self.0.strgs.cons.values[idx].1))
                        .finish()
                }
                Strs => {
                    assert_eq!(data >> (self::BITS - arity::BITS), 0);
                    let idx = data as usize;
                    f.debug_tuple("Strs")
                        .field(&n)
                        .field(&P(self.0, &self.0.strgs.strs.values[idx].1))
                        .finish()
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        // assert!((1 << (self::BITS - arity::BITS)) - 1 < crate::cell::addr::MAX, "{} {}", (1usize << (self::BITS - arity::BITS)) - 1, crate::cell::addr::MAX);
        assert!(tag::BITS + arity::BITS + self::SIZE * 4 <= self::BITS);
        assert!(self::BITS <= Raw::BITS);
    }
}
