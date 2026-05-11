use super::Raw;
use super::rg;

pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;

pub mod tag {
    pub const BITS: u32 = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Block,
        Neck,
        Get,
        Set,
        Down, // Cut, Trim, Clip, Mow, Shave, Shear, Prune, Snip?
    }
}

pub use Tag::*;
pub use tag::Tag;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Block as Raw => Block,
            tag if tag == Neck as Raw => Neck,
            tag if tag == Get as Raw => Get,
            tag if tag == Set as Raw => Set,
            tag if tag == Down as Raw => Down,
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

pub fn block() -> Insn {
    let value = 0;
    Insn(Block as Raw | value << tag::BITS)
}

pub fn neck() -> Insn {
    let value = 0;
    Insn(Neck as Raw | value << tag::BITS)
}

pub fn get(v: rg::Rg) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    Insn(Get as Raw | value << tag::BITS)
}

pub fn set(v: rg::Rg) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    Insn(Set as Raw | value << tag::BITS)
}

pub fn down(v: rg::Rg) -> Insn {
    let mut value = 0;
    value = v.into_raw() as Raw | value << rg::BITS;
    Insn(Down as Raw | value << tag::BITS)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::rg;
    use super::{Block, Down, Get, Neck, Set};
    use crate::Machine;
    use crate::debug::P;

    impl Debug for P<&Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let data = self.1.value();
            match tag {
                Block => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("Block").finish()
                }
                Neck => {
                    debug_assert_eq!(data, 0);
                    f.debug_tuple("Neck").finish()
                }
                Get => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Get").field(&v).finish()
                }
                Set => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Set").field(&v).finish()
                }
                Down => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe { rg::from_raw(data as rg::Raw) };
                    f.debug_tuple("Down").field(&v).finish()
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
        assert!(self::BITS <= Raw::BITS);
    }
}
