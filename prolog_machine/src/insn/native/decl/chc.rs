use super::Raw;
use super::addr;

pub const BITS: u32 = super::BITS;

pub mod tag {
    pub const BITS: u32 = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        TryMeElse,
        RetryMeElse,
        TrustMe,
        Try,
        Retry,
        Trust,
    }
}

pub use Tag::*;
pub use tag::Tag;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << super::tag::BITS) - 1) {
            tag if tag == super::TryMeElse as Raw => TryMeElse,
            tag if tag == super::RetryMeElse as Raw => RetryMeElse,
            tag if tag == super::TrustMe as Raw => TrustMe,
            tag if tag == super::Tag0::Try as Raw => Try,
            tag if tag == super::Tag0::Retry as Raw => Retry,
            tag if tag == super::Tag0::Trust as Raw => Trust,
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

pub fn try_me_else(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let shift = super::tag::BITS + super::flags::BITS;
    let value = l as Raw;
    Insn(super::TryMeElse as Raw | value << shift)
}

pub fn retry_me_else(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let shift = super::tag::BITS + super::flags::BITS;
    let value = l as Raw;
    Insn(super::RetryMeElse as Raw | value << shift)
}

pub fn trust_me() -> Insn {
    let shift = super::tag::BITS + super::flags::BITS;
    let value = 0;
    Insn(super::TrustMe as Raw | value << shift)
}

pub fn r#try(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let shift = super::tag::BITS + super::flags::BITS;
    let value = l as Raw;
    Insn(super::Tag0::Try as Raw | value << shift)
}

pub fn retry(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let shift = super::tag::BITS + super::flags::BITS;
    let value = l as Raw;
    Insn(super::Tag0::Retry as Raw | value << shift)
}

pub fn trust(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let shift = super::tag::BITS + super::flags::BITS;
    let value = l as Raw;
    Insn(super::Tag0::Trust as Raw | value << shift)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::addr;
    use super::{Retry, RetryMeElse, Trust, TrustMe, Try, TryMeElse};
    use crate::Machine;
    use crate::debug::P;

    impl Debug for P<&Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let data = self.1.value();
            match tag {
                TryMeElse => {
                    debug_assert_eq!(data >> addr::BITS, 0);
                    let l = data as addr::Raw;
                    f.debug_tuple("TryMeElse").field(&l).finish()
                }
                RetryMeElse => {
                    debug_assert_eq!(data >> addr::BITS, 0);
                    let l = data as addr::Raw;
                    f.debug_tuple("RetryMeElse").field(&l).finish()
                }
                TrustMe => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("TrustMe").finish()
                }
                Try => {
                    debug_assert_eq!(data >> addr::BITS, 0);
                    let l = data as addr::Raw;
                    f.debug_tuple("Try").field(&l).finish()
                }
                Retry => {
                    debug_assert_eq!(data >> addr::BITS, 0);
                    let l = data as addr::Raw;
                    f.debug_tuple("Retry").field(&l).finish()
                }
                Trust => {
                    debug_assert_eq!(data >> addr::BITS, 0);
                    let l = data as addr::Raw;
                    f.debug_tuple("Trust").field(&l).finish()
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
        assert!(addr::BITS <= bits);
        assert!(self::BITS <= Raw::BITS);
    }
}
