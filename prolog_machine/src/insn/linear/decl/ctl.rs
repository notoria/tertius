use super::Raw;
use super::{pa, rg};

pub const BITS: u32 = super::BITS;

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
        match self.0 & ((1 << super::tag::BITS) - 1) {
            tag if tag == super::Allocate as Raw => Allocate,
            tag if tag == super::Deallocate as Raw => Deallocate,
            tag if tag == super::Call as Raw => Call,
            tag if tag == super::Execute as Raw => Execute,
            tag if tag == super::Return as Raw => Return,
            tag if tag == super::Proceed as Raw => Proceed,
            _ => unreachable!(),
        }
    }

    pub fn value(&self) -> Raw {
        self.0 >> (super::tag::BITS + super::flags::BITS)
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
    let shift = super::tag::BITS + super::flags::BITS;
    let mut value = 0;
    value = nop as Raw | value << rg::BITS;
    Insn(super::Allocate as Raw | value << shift)
}

pub fn deallocate() -> Insn {
    let shift = super::tag::BITS + super::flags::BITS;
    let value = 0;
    Insn(super::Deallocate as Raw | value << shift)
}

pub fn call(pa: pa::Pa, nop: rg::Raw) -> Insn {
    assert_eq!(nop >> (rg::BITS - rg::tag::BITS), 0);
    let shift = super::tag::BITS + super::flags::BITS;
    let mut value = 0;
    value = nop as Raw | value << rg::BITS;
    value = pa.into_raw() as Raw | value << pa::BITS;
    Insn(super::Call as Raw | value << shift)
}

pub fn execute(pa: pa::Pa) -> Insn {
    let shift = super::tag::BITS + super::flags::BITS;
    let mut value = 0;
    value = pa.into_raw() as Raw | value << pa::BITS;
    Insn(super::Execute as Raw | value << shift)
}

pub fn r#return() -> Insn {
    let shift = super::tag::BITS + super::flags::BITS;
    let value = 0;
    Insn(super::Return as Raw | value << shift)
}

pub fn proceed() -> Insn {
    let shift = super::tag::BITS + super::flags::BITS;
    let value = 0;
    Insn(super::Proceed as Raw | value << shift)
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
        let bits =
            self::BITS - super::super::tag::BITS - super::super::flags::BITS;
        assert!(rg::BITS <= bits);
        assert!(pa::BITS + rg::BITS <= bits);
        assert!(self::BITS <= Raw::BITS);
    }
}
