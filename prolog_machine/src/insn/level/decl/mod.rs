#![allow(unused_unsafe)]
pub mod addr;
// Predicate Address.
pub mod pa;
// Registers.
pub mod rg;
// Sub-instructions.
pub mod chc;
pub mod ctl;
pub mod cut;
pub mod get;
pub mod put;
pub mod set;
pub mod swo;
pub mod uni;

pub use pa::Pa;
pub use rg::Rg;

pub type Raw = u64;

pub const BITS: u32 = Raw::BITS;

pub mod tag {
    pub const BITS: u32 = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Put,
        Get,
        Set,
        Uni,
        Ctl,
        Chc,
        SwO,
        Cut,
    }
}

pub use Tag::*;
pub use tag::Tag;

pub mod flags {
    pub const BITS: u32 = 2;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS as Raw) - 1) {
            tag if tag == Put as Raw => Put,
            tag if tag == Get as Raw => Get,
            tag if tag == Set as Raw => Set,
            tag if tag == Uni as Raw => Uni,
            tag if tag == Ctl as Raw => Ctl,
            tag if tag == Chc as Raw => Chc,
            tag if tag == SwO as Raw => SwO,
            tag if tag == Cut as Raw => Cut,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn value(&self) -> Raw {
        self.0 >> (tag::BITS + flags::BITS)
    }

    pub fn into_raw(&self) -> Raw {
        self.0
    }
}

pub unsafe fn from_raw(raw: Raw) -> Insn {
    Insn(raw)
}

impl From<put::Insn> for Insn {
    fn from(insn: put::Insn) -> Insn {
        Insn(Put as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<get::Insn> for Insn {
    fn from(insn: get::Insn) -> Insn {
        Insn(Get as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<set::Insn> for Insn {
    fn from(insn: set::Insn) -> Insn {
        Insn(Set as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<uni::Insn> for Insn {
    fn from(insn: uni::Insn) -> Insn {
        Insn(Uni as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<ctl::Insn> for Insn {
    fn from(insn: ctl::Insn) -> Insn {
        Insn(Ctl as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<chc::Insn> for Insn {
    fn from(insn: chc::Insn) -> Insn {
        Insn(Chc as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<swo::Insn> for Insn {
    fn from(insn: swo::Insn) -> Insn {
        Insn(SwO as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

impl From<cut::Insn> for Insn {
    fn from(insn: cut::Insn) -> Insn {
        Insn(Cut as Raw | insn.into_raw() << (tag::BITS + flags::BITS))
    }
}

const FLAG: u32 = tag::BITS + 0;
const MARK: u32 = tag::BITS + 1;

pub fn mark(insn: &mut Insn) {
    insn.0 |= 1 << MARK
}

pub fn unmark(insn: &mut Insn) {
    insn.0 &= !(1 << MARK)
}

pub fn is_marked(insn: &Insn) -> bool {
    insn.0 & (1 << MARK) != 0
}

pub fn flag(insn: &mut Insn) {
    insn.0 |= 1 << FLAG
}

pub fn unflag(insn: &mut Insn) {
    insn.0 &= !(1 << FLAG)
}

pub fn is_flagged(insn: &Insn) -> bool {
    insn.0 & (1 << FLAG) != 0
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::{Chc, Ctl, Cut, Get, Put, Set, SwO, Uni};
    use super::{chc, ctl, cut, get, put, set, swo, uni};
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match (self.1.tag(), self.1.value()) {
                (Put, insn) => {
                    let insn = unsafe { put::from_raw(insn) };
                    f.debug_tuple("Put").field(&P(self.0, insn)).finish()
                }
                (Get, insn) => {
                    let insn = unsafe { get::from_raw(insn) };
                    f.debug_tuple("Get").field(&P(self.0, insn)).finish()
                }
                (Set, insn) => {
                    let insn = unsafe { set::from_raw(insn) };
                    f.debug_tuple("Set").field(&P(self.0, insn)).finish()
                }
                (Uni, insn) => {
                    let insn = unsafe { uni::from_raw(insn) };
                    f.debug_tuple("Uni").field(&P(self.0, insn)).finish()
                }
                (Ctl, insn) => {
                    let insn = unsafe { ctl::from_raw(insn) };
                    f.debug_tuple("Ctl").field(&P(self.0, insn)).finish()
                }
                (Chc, insn) => {
                    let insn = unsafe { chc::from_raw(insn) };
                    f.debug_tuple("Chc").field(&P(self.0, insn)).finish()
                }
                (SwO, insn) => {
                    let insn = unsafe { swo::from_raw(insn) };
                    f.debug_tuple("SwO").field(&P(self.0, insn)).finish()
                }
                (Cut, insn) => {
                    let insn = unsafe { cut::from_raw(insn) };
                    f.debug_tuple("Cut").field(&P(self.0, insn)).finish()
                }
            }
        }
    }
}
