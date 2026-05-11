use super::Raw;
use crate::arity;

pub mod atom;
pub mod flt;
pub mod int;
pub mod pi;

pub use atom::Atom;
pub use flt::Flt;
pub use int::Int;
pub use pi::Pi;

#[cfg(feature = "cell32")]
pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS;
// -12 due to PutStructure/GetStructure PutConstant/GetConstant
#[cfg(feature = "cell64")]
pub const BITS: u32 = super::BITS - super::tag::BITS - super::flags::BITS - 12;

pub mod tag {
    pub const BITS: u32 = 2;

    #[cfg_attr(feature = "cell32", repr(u32))]
    #[cfg_attr(feature = "cell64", repr(u64))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub enum Tag {
        Flt,
        Int,
        Atom,
    }
}

pub use Tag::*;
pub use tag::Tag;

// Con32: |Tag:2|Value:26|
// Con64: |Tag:2|Value:46|

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Con(Raw);

impl Con {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Flt as Raw => Flt,
            tag if tag == Int as Raw => Int,
            tag if tag == Atom as Raw => Atom,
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

pub unsafe fn from_raw(raw: Raw) -> Con {
    Con(raw)
}

pub fn from_flt(flt: flt::Flt) -> Con {
    Con(Flt as Raw | flt.into_raw() << tag::BITS)
}

pub fn from_int(int: int::Int) -> Con {
    Con(Int as Raw | int.into_raw() << tag::BITS)
}

pub fn from_atom(atom: atom::Atom) -> Con {
    let mut value = atom.into_raw() as Raw;
    value <<= arity::BITS;
    Con(Atom as Raw | value << tag::BITS)
}

/*
impl From<flt::Flt> for Con {
    fn from(flt: flt::Flt) -> Con {
        Con(Flt as Raw | flt.into_raw() << tag::BITS)
    }
}

impl From<int::Int> for Con {
    fn from(int: int::Int) -> Con {
        Con(Int as Raw | int.into_raw() << tag::BITS)
    }
}

impl From<atom::Atom> for Con {
    fn from(atom: atom::Atom) -> Con {
        let mut value = atom.into_raw() as Raw;
        value <<= arity::BITS;
        Con(Atom as Raw | value << tag::BITS)
    }
}
// */

mod debug {
    use core::fmt::{self, Debug};

    use super::Con;
    use super::{Atom, Flt, Int};
    use super::{atom, flt, int};
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Con> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match (self.1.tag(), self.1.value()) {
                (Flt, value) => {
                    let flt = unsafe { flt::from_raw(value) };
                    f.debug_tuple("Flt").field(&P(self.0, flt)).finish()
                }
                (Int, value) => {
                    let int = unsafe { int::from_raw(value) };
                    f.debug_tuple("Int").field(&P(self.0, int)).finish()
                }
                (Atom, value) => {
                    let atom = unsafe { atom::from_raw(value) };
                    f.debug_tuple("Atom").field(&P(self.0, atom)).finish()
                }
            }
        }
    }

    //*
    use core::cmp::Ordering;

    impl<'a> PartialOrd for P<&'a Machine, Con> {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl<'a> Ord for P<&'a Machine, Con> {
        fn cmp(&self, other: &Self) -> Ordering {
            match self.1.tag().cmp(&other.1.tag()) {
                Ordering::Equal => match self.1.tag() {
                    Flt => {
                        let flt0 = unsafe { flt::from_raw(self.1.value()) };
                        let flt1 = unsafe { flt::from_raw(other.1.value()) };
                        P(self.0, flt0).cmp(&P(self.0, flt1))
                    }
                    Int => {
                        let int0 = unsafe { int::from_raw(self.1.value()) };
                        let int1 = unsafe { int::from_raw(other.1.value()) };
                        P(self.0, int0).cmp(&P(self.0, int1))
                    }
                    Atom => {
                        let atom0 = unsafe { atom::from_raw(self.1.value()) };
                        let atom1 = unsafe { atom::from_raw(other.1.value()) };
                        P(self.0, atom0).cmp(&P(self.0, atom1))
                    }
                },
                ordering => ordering,
            }
        }
    }

    impl<'a> PartialEq for P<&'a Machine, Con> {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }

    impl<'a> Eq for P<&'a Machine, Con> {}
    // */
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::BITS <= super::super::BITS);
    }
}
