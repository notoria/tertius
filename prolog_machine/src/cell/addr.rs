use super::Raw;

pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;
pub const MAX: usize = (1 << (self::BITS - tag::BITS)) - 1;

pub mod tag {
    pub const BITS: u32 = 2;

    #[cfg_attr(feature = "cell32", repr(u32))]
    #[cfg_attr(feature = "cell64", repr(u64))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub enum Tag {
        Reg,
        Heap,
        Stack,
    }
}

pub use Tag::*;
pub use tag::Tag;

// Addr32: |Tag:2|Value:26|
// Addr64: |Tag:2|Value:58|

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Addr(Raw);

impl Addr {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Reg as Raw => Reg,
            tag if tag == Heap as Raw => Heap,
            tag if tag == Stack as Raw => Stack,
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
impl fmt::Debug for Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.tag() {
            Reg => "Reg",
            Heap => "Heap",
            Stack => "Stack",
        };
        f.debug_tuple(name).field(&self.value()).finish()
    }
}

use core::cmp::Ordering;
impl PartialOrd for Addr {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Addr {
    fn cmp(&self, other: &Self) -> Ordering {
        // self.tag().cmp(&other.tag()).then(self.value().cmp(&other.value()))
        self.0.rotate_right(tag::BITS).cmp(&other.0.rotate_right(tag::BITS))
    }
}

pub unsafe fn from_raw(raw: Raw) -> Addr {
    Addr(raw)
}

pub fn reg(addr: usize) -> Addr {
    let addr: Raw = addr as _;
    debug_assert_eq!(addr >> (self::BITS - tag::BITS), 0);
    Addr(Reg as Raw | addr << tag::BITS)
}

pub fn heap(addr: usize) -> Addr {
    let addr: Raw = addr as _;
    debug_assert_eq!(addr >> (self::BITS - tag::BITS), 0);
    Addr(Heap as Raw | addr << tag::BITS)
}

pub fn stack(addr: usize) -> Addr {
    let addr: Raw = addr as _;
    debug_assert_eq!(addr >> (self::BITS - tag::BITS), 0);
    Addr(Stack as Raw | addr << tag::BITS)
}

impl From<Addr> for (Tag, usize) {
    fn from(addr: Addr) -> Self {
        (addr.tag(), addr.value() as _)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::BITS <= super::super::BITS);
    }
}
