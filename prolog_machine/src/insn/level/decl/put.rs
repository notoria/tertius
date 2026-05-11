use super::Raw;
use super::rg;
use crate::arity;
use crate::cell::con;

pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;

pub mod tag {
    pub const BITS: u32 = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Variable,
        Value,
        UnsafeValue,
        Structure,
        List,
        Constant,
    }
}

pub use Tag::*;
pub use tag::Tag;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Variable as Raw => Variable,
            tag if tag == Value as Raw => Value,
            tag if tag == UnsafeValue as Raw => UnsafeValue,
            tag if tag == Structure as Raw => Structure,
            tag if tag == List as Raw => List,
            tag if tag == Constant as Raw => Constant,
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

pub fn variable(v: rg::Rg, a: crate::Arity) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    value = *a as Raw | value << arity::BITS;
    Insn(Variable as Raw | value << tag::BITS)
}

pub fn value(v: rg::Rg, a: crate::Arity) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    value = *a as Raw | value << arity::BITS;
    Insn(Value as Raw | value << tag::BITS)
}

pub fn unsafe_value(v: rg::Rg, a: crate::Arity) -> Insn {
    assert_eq!(v.tag(), rg::Y);
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    value = *a as Raw | value << arity::BITS;
    Insn(UnsafeValue as Raw | value << tag::BITS)
}

pub fn structure(pi: con::Pi, a: crate::Arity) -> Insn {
    let mut value = 0;
    value = pi.into_raw() as Raw | value << con::BITS;
    value = *a as Raw | value << arity::BITS;
    Insn(Structure as Raw | value << tag::BITS)
}

pub fn list(a: crate::Arity) -> Insn {
    let mut value = 0;
    value = *a as Raw | value << arity::BITS;
    Insn(List as Raw | value << tag::BITS)
}

pub fn constant(c: con::Con, a: crate::Arity) -> Insn {
    let mut value = 0;
    value = c.into_raw() as Raw | value << con::BITS;
    value = *a as Raw | value << arity::BITS;
    Insn(Constant as Raw | value << tag::BITS)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::{Constant, List, Structure, UnsafeValue, Value, Variable};
    use super::{arity, con, rg};
    use crate::Machine;
    use crate::cell;
    use crate::debug::P;

    impl Debug for P<&Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let mut data = self.1.value();
            let i = (data & ((1 << arity::BITS) - 1)) as usize;
            data >>= arity::BITS;
            match tag {
                Variable => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Variable")
                        .field(&v)
                        .field(&rg::x(i))
                        .finish()
                }
                Value => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Value").field(&v).field(&rg::x(i)).finish()
                }
                UnsafeValue => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    debug_assert_eq!(v.tag(), rg::Y);
                    f.debug_tuple("UnsafeValue")
                        .field(&v)
                        .field(&rg::x(i))
                        .finish()
                }
                Structure => {
                    debug_assert_eq!(data >> con::BITS, 0);
                    let pi = unsafe { con::pi::from_raw(data as cell::Raw) };
                    f.debug_tuple("Structure")
                        .field(&P(self.0, pi))
                        .field(&rg::x(i))
                        .finish()
                }
                List => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("List").field(&rg::x(i)).finish()
                }
                Constant => {
                    debug_assert_eq!(data >> con::BITS, 0);
                    let c = unsafe { con::from_raw(data as cell::Raw) };
                    f.debug_tuple("Constant")
                        .field(&P(self.0, c))
                        .field(&rg::x(i))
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
        assert!(tag::BITS + rg::BITS + arity::BITS <= self::BITS);
        assert!(tag::BITS + con::BITS + arity::BITS <= self::BITS);
        assert!(self::BITS <= Raw::BITS);
    }
}
