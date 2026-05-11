pub mod addr;
pub mod con;

#[cfg(feature = "cell32")]
pub type Raw = u32;
#[cfg(feature = "cell64")]
pub type Raw = u64;

pub const BITS: u32 = Raw::BITS;

pub mod tag {
    pub const BITS: u32 = 2;

    #[cfg_attr(feature = "cell32", repr(u32))]
    #[cfg_attr(feature = "cell64", repr(u64))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Ref,
        Con,
        Lis,
        Str,
    }
}

pub use Tag::*;
pub use tag::Tag;

pub mod flags {
    pub const BITS: u32 = 2;
}

// Cell32: |Tag:2|Flag:1|Mark:1|Value:28|
// Cell64: |Tag:2|Flag:1|Mark:1|Value:60|

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell(Raw);

impl Cell {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Ref as Raw => Ref,
            tag if tag == Con as Raw => Con,
            tag if tag == Lis as Raw => Lis,
            tag if tag == Str as Raw => Str,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn value(&self) -> Raw {
        self.0 >> (tag::BITS + flags::BITS)
    }

    pub fn into_raw(self) -> Raw {
        self.0
    }
}

use core::fmt;

impl fmt::Debug for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // let name = match self.tag() {
        //     Ref => "Ref",
        //     Con => "Con",
        //     Lis => "Lis",
        //     Str => "Str",
        // };
        // f.debug_struct(name).finish_non_exhaustive()
        self.tag().fmt(f)
    }
}

pub unsafe fn from_raw(raw: Raw) -> Cell {
    Cell(raw)
}

pub fn from_ref(a: addr::Addr) -> Cell {
    Cell(Ref as Raw | a.into_raw() << (tag::BITS + flags::BITS))
}

pub fn from_con(c: con::Con) -> Cell {
    Cell(Con as Raw | c.into_raw() << (tag::BITS + flags::BITS))
}

pub fn from_lis(i: usize) -> Cell {
    let i: Raw = i as _;
    debug_assert_eq!(
        i >> (self::BITS - tag::BITS - flags::BITS - addr::tag::BITS),
        0
    );
    let value = i as Raw & ((1 << (self::BITS - tag::BITS - flags::BITS)) - 1);
    Cell(Lis as Raw | value << (tag::BITS + flags::BITS))
}

pub fn from_str(i: usize) -> Cell {
    let i: Raw = i as _;
    debug_assert_eq!(
        i >> (self::BITS - tag::BITS - flags::BITS - addr::tag::BITS),
        0
    );
    let value = i as Raw & ((1 << (self::BITS - tag::BITS - flags::BITS)) - 1);
    Cell(Str as Raw | value << (tag::BITS + flags::BITS))
}

pub fn from_pi(pi: con::Pi) -> Cell {
    self::from_con(pi.into_con())
}

const FLAG: u32 = tag::BITS + 0;
const MARK: u32 = tag::BITS + 1;

pub fn mark(cell: &mut Cell) {
    cell.0 |= 1 << MARK
}

pub fn unmark(cell: &mut Cell) {
    cell.0 &= !(1 << MARK)
}

pub fn is_marked(cell: &Cell) -> bool {
    cell.0 & (1 << MARK) != 0
}

pub fn flag(cell: &mut Cell) {
    cell.0 |= 1 << FLAG
}

pub fn unflag(cell: &mut Cell) {
    cell.0 &= !(1 << FLAG)
}

pub fn is_flagged(cell: &Cell) -> bool {
    cell.0 & (1 << FLAG) != 0
}

pub fn hput(cell: &mut Cell, i: usize) -> Option<usize> {
    match cell.tag() {
        Ref => {
            let a0 = unsafe { addr::from_raw(cell.value()) };
            let addr::Heap = a0.tag() else { return None };
            let j = a0.value() as usize;
            let a = addr::heap(i);
            // let bits = tag::BITS + flags::BITS + addr::tag::BITS;
            let bits = tag::BITS + flags::BITS;
            let raw =
                cell.into_raw() & ((1 << bits) - 1) | a.into_raw() << bits;
            *cell = Cell(raw);
            Some(j as usize)
        }
        Con => None,
        Lis | Str => {
            let j = cell.value() as usize;
            let bits = tag::BITS + flags::BITS;
            // let bits = tag::BITS + flags::BITS + addr::tag::BITS;
            let raw = cell.into_raw() & ((1 << bits) - 1) | (i as Raw) << bits;
            *cell = Cell(raw);
            Some(j)
        }
    }
}

pub fn hget(cell: &Cell) -> Option<usize> {
    match cell.tag() {
        Ref => {
            let a = unsafe { addr::from_raw(cell.value()) };
            let addr::Heap = a.tag() else { return None };
            Some(a.value() as usize)
        }
        Con => None,
        Lis | Str => Some(cell.value() as usize),
    }
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Cell;
    use super::{Con, Lis, Ref, Str};
    use super::{addr, con};
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Cell> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match (self.1.tag(), self.1.value()) {
                (Ref, value) => {
                    let a = unsafe { addr::from_raw(value) };
                    f.debug_tuple("Ref").field(&a).finish()
                }
                (Con, value) => {
                    use con::pi;

                    let c = unsafe { con::from_raw(value) };
                    match c.tag() {
                        con::Atom => {
                            let pi = unsafe { pi::from_raw(c.value()) };
                            if *pi.arity() > 0 {
                                P(self.0, pi).fmt(f)
                            } else {
                                f.debug_tuple("Con")
                                    .field(&P(self.0, c))
                                    .finish()
                            }
                        }
                        _ => f.debug_tuple("Con").field(&P(self.0, c)).finish(),
                    }
                }
                (Lis, value) => f.debug_tuple("Lis").field(&value).finish(),
                (Str, value) => f.debug_tuple("Str").field(&value).finish(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::BITS <= usize::BITS);
        assert!(self::BITS <= Raw::BITS);
        assert!(tag::BITS + flags::BITS + con::BITS <= self::BITS);
        assert!(tag::BITS + flags::BITS + addr::BITS <= self::BITS);
    }

    #[test]
    fn minimum() {
        assert!(32 <= self::BITS);
    }
}
