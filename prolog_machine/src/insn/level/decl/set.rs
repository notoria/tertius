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
        LocalValue,
        Constant,
        Void,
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
            tag if tag == LocalValue as Raw => LocalValue,
            tag if tag == Constant as Raw => Constant,
            tag if tag == Void as Raw => Void,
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

pub fn variable(v: rg::Rg) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    Insn(Variable as Raw | value << tag::BITS)
}

pub fn value(v: rg::Rg) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    Insn(Value as Raw | value << tag::BITS)
}

pub fn local_value(v: rg::Rg) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    Insn(LocalValue as Raw | value << tag::BITS)
}

pub fn constant(c: con::Con) -> Insn {
    let mut value = 0;
    value = c.into_raw() as Raw | value << con::BITS;
    Insn(Constant as Raw | value << tag::BITS)
}

pub fn void(n: arity::Arity) -> Insn {
    let mut value = 0;
    value = *n as Raw | value << arity::BITS;
    Insn(Void as Raw | value << tag::BITS)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::{Constant, LocalValue, Value, Variable, Void};
    use super::{arity, rg};
    use crate::Machine;
    use crate::cell;
    use crate::debug::P;

    impl Debug for P<&Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let data = self.1.value();
            match tag {
                Variable => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Variable").field(&v).finish()
                }
                Value => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Value").field(&v).finish()
                }
                LocalValue => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("LocalValue").field(&v).finish()
                }
                Constant => {
                    debug_assert_eq!(data >> cell::con::BITS, 0);
                    let c = unsafe { cell::con::from_raw(data as cell::Raw) };
                    f.debug_tuple("Constant").field(&P(self.0, c)).finish()
                }
                Void => {
                    debug_assert_eq!(data >> arity::BITS, 0);
                    let n = unsafe { arity::from_raw(data as arity::Raw) };
                    f.debug_tuple("Void").field(&*n).finish()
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
        assert!(tag::BITS + rg::BITS <= self::BITS);
        assert!(tag::BITS + con::BITS <= self::BITS);
        assert!(tag::BITS + arity::BITS <= self::BITS);
        assert!(self::BITS <= Raw::BITS);
    }
}
