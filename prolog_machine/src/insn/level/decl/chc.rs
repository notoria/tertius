use super::Raw;
use super::addr;

pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;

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
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == TryMeElse as Raw => TryMeElse,
            tag if tag == RetryMeElse as Raw => RetryMeElse,
            tag if tag == TrustMe as Raw => TrustMe,
            tag if tag == Try as Raw => Try,
            tag if tag == Retry as Raw => Retry,
            tag if tag == Trust as Raw => Trust,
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

pub fn try_me_else(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let value = l as Raw;
    Insn(TryMeElse as Raw | value << tag::BITS)
}

pub fn retry_me_else(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let value = l as Raw;
    Insn(RetryMeElse as Raw | value << tag::BITS)
}

pub fn trust_me() -> Insn {
    let value = 0;
    Insn(TrustMe as Raw | value << tag::BITS)
}

pub fn r#try(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let value = l as Raw;
    Insn(Try as Raw | value << tag::BITS)
}

pub fn retry(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let value = l as Raw;
    Insn(Retry as Raw | value << tag::BITS)
}

pub fn trust(l: addr::Raw) -> Insn {
    assert!(l <= addr::MAX);
    let value = l as Raw;
    Insn(Trust as Raw | value << tag::BITS)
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
        assert!(tag::BITS + addr::BITS <= self::BITS);
        assert!(self::BITS <= Raw::BITS);
    }
}
