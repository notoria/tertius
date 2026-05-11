use super::Raw;
use super::{pa, rg};

pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;

pub mod tag {
    pub const BITS: u32 = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Allocate,
        Deallocate,
        Call,
        Execute,
        Return,
        Proceed,
    }
}

pub use Tag::*;
pub use tag::Tag;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Allocate as Raw => Allocate,
            tag if tag == Deallocate as Raw => Deallocate,
            tag if tag == Call as Raw => Call,
            tag if tag == Execute as Raw => Execute,
            tag if tag == Return as Raw => Return,
            tag if tag == Proceed as Raw => Proceed,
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

pub fn allocate(nop: rg::Raw) -> Insn {
    assert!(nop <= 1 << (rg::BITS - rg::tag::BITS));
    let mut value = 0;
    value = nop as Raw | value << rg::BITS;
    Insn(Allocate as Raw | value << tag::BITS)
}

pub fn deallocate() -> Insn {
    let value = 0;
    Insn(Deallocate as Raw | value << tag::BITS)
}

pub fn call(pa: pa::Pa, nop: rg::Raw) -> Insn {
    assert_eq!(nop >> (rg::BITS - rg::tag::BITS), 0);
    let mut value = 0;
    value = nop as Raw | value << rg::BITS;
    value = pa.into_raw() as Raw | value << pa::BITS;
    Insn(Call as Raw | value << tag::BITS)
}

pub fn execute(pa: pa::Pa) -> Insn {
    let mut value = 0;
    value = pa.into_raw() as Raw | value << pa::BITS;
    Insn(Execute as Raw | value << tag::BITS)
}

pub fn r#return() -> Insn {
    let value = 0;
    Insn(Return as Raw | value << tag::BITS)
}

pub fn proceed() -> Insn {
    let value = 0;
    Insn(Proceed as Raw | value << tag::BITS)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::{Allocate, Call, Deallocate, Execute, Proceed, Return};
    use super::{pa, rg};
    use crate::Machine;
    use crate::debug::P;

    impl Debug for P<&Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let mut data = self.1.value();
            match tag {
                Allocate => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let nop = data as rg::Raw;
                    f.debug_tuple("Allocate").field(&nop).finish()
                }
                Deallocate => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("Deallocate").finish()
                }
                Call => {
                    let pa = unsafe {
                        let value = data & ((1 << pa::BITS) - 1);
                        pa::from_raw(value as super::Raw)
                    };
                    data >>= pa::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let nop = unsafe { data as rg::Raw };
                    f.debug_tuple("Call")
                        .field(&P(self.0, pa))
                        .field(&nop)
                        .finish()
                }
                Execute => {
                    let pa = unsafe {
                        let value = data & ((1 << pa::BITS) - 1);
                        pa::from_raw(value as super::Raw)
                    };
                    f.debug_tuple("Execute").field(&P(self.0, pa)).finish()
                }
                Return => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("Return").finish()
                }
                Proceed => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("Proceed").finish()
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
        assert!(tag::BITS + pa::BITS + rg::BITS <= self::BITS);
        assert!(self::BITS <= Raw::BITS);
    }
}
