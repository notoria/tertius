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

// pub use addr::Addr;
pub use pa::Pa;
pub use rg::Rg;

pub type Raw = u64;

pub const BITS: u32 = Raw::BITS;

pub mod tag {
    pub const BITS: u32 = 6;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag0 {
        Halt,
        // Put instructions.
        PutVariable,
        PutValue,
        PutUnsafeValue,
        PutStructure,
        PutList,
        PutConstant,
        // Get instructions.
        GetVariable,
        GetValue,
        GetStructure,
        GetList,
        GetConstant,
        // Set instructions.
        SetVariable,
        SetValue,
        SetLocalValue,
        SetConstant,
        SetVoid,
        // Unify instructions.
        UnifyVariable,
        UnifyValue,
        UnifyLocalValue,
        UnifyConstant,
        UnifyVoid,
        // Control instructions.
        Allocate,
        Deallocate,
        Call,
        Execute,
        Return,
        Proceed,
        // Choice instructions.
        TryMeElse,
        RetryMeElse,
        TrustMe,
        Try,
        Retry,
        Trust,
        // Indexing instructions.
        SwitchOnTerm,
        SwitchOnConstant,
        SwitchOnStructure,
        // Cut instructions.
        CutBlock,
        CutNeck,
        GetLevel,
        SetLevel,
        CutDown,
    }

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
pub use Tag0::*;
pub use tag::{Tag, Tag0};

pub mod flags {
    pub const BITS: u32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Insn(Raw);

impl Insn {
    pub fn tag0(&self) -> Tag0 {
        match self.0 & ((1 << tag::BITS as Raw) - 1) {
            tag if tag == Halt as Raw => Halt,
            // Put instructions.
            tag if tag == PutVariable as Raw => PutVariable,
            tag if tag == PutValue as Raw => PutValue,
            tag if tag == PutUnsafeValue as Raw => PutUnsafeValue,
            tag if tag == PutStructure as Raw => PutStructure,
            tag if tag == PutList as Raw => PutList,
            tag if tag == PutConstant as Raw => PutConstant,
            // Get instructions.
            tag if tag == GetVariable as Raw => GetVariable,
            tag if tag == GetValue as Raw => GetValue,
            tag if tag == GetStructure as Raw => GetStructure,
            tag if tag == GetList as Raw => GetList,
            tag if tag == GetConstant as Raw => GetConstant,
            // Set instructions.
            tag if tag == SetVariable as Raw => SetVariable,
            tag if tag == SetValue as Raw => SetValue,
            tag if tag == SetLocalValue as Raw => SetLocalValue,
            tag if tag == SetConstant as Raw => SetConstant,
            tag if tag == SetVoid as Raw => SetVoid,
            // Unify instructions.
            tag if tag == UnifyVariable as Raw => UnifyVariable,
            tag if tag == UnifyValue as Raw => UnifyValue,
            tag if tag == UnifyLocalValue as Raw => UnifyLocalValue,
            tag if tag == UnifyConstant as Raw => UnifyConstant,
            tag if tag == UnifyVoid as Raw => UnifyVoid,
            // Control instructions.
            tag if tag == Allocate as Raw => Allocate,
            tag if tag == Deallocate as Raw => Deallocate,
            tag if tag == Call as Raw => Call,
            tag if tag == Execute as Raw => Execute,
            tag if tag == Return as Raw => Return,
            tag if tag == Proceed as Raw => Proceed,
            // Choice instructions.
            tag if tag == TryMeElse as Raw => TryMeElse,
            tag if tag == RetryMeElse as Raw => RetryMeElse,
            tag if tag == TrustMe as Raw => TrustMe,
            tag if tag == Tag0::Try as Raw => Try,
            tag if tag == Tag0::Retry as Raw => Retry,
            tag if tag == Tag0::Trust as Raw => Trust,
            // Indexing instructions.
            tag if tag == SwitchOnTerm as Raw => SwitchOnTerm,
            tag if tag == SwitchOnConstant as Raw => SwitchOnConstant,
            tag if tag == SwitchOnStructure as Raw => SwitchOnStructure,
            // Cut instructions.
            tag if tag == CutBlock as Raw => CutBlock,
            tag if tag == CutNeck as Raw => CutNeck,
            tag if tag == GetLevel as Raw => GetLevel,
            tag if tag == SetLevel as Raw => SetLevel,
            tag if tag == CutDown as Raw => CutDown,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS as Raw) - 1) {
            tag if tag == Halt as Raw => unreachable!(),
            // Put instructions.
            tag if tag == PutVariable as Raw => Put,
            tag if tag == PutValue as Raw => Put,
            tag if tag == PutUnsafeValue as Raw => Put,
            tag if tag == PutStructure as Raw => Put,
            tag if tag == PutList as Raw => Put,
            tag if tag == PutConstant as Raw => Put,
            // Get instructions.
            tag if tag == GetVariable as Raw => Get,
            tag if tag == GetValue as Raw => Get,
            tag if tag == GetStructure as Raw => Get,
            tag if tag == GetList as Raw => Get,
            tag if tag == GetConstant as Raw => Get,
            // Set instructions.
            tag if tag == SetVariable as Raw => Set,
            tag if tag == SetValue as Raw => Set,
            tag if tag == SetLocalValue as Raw => Set,
            tag if tag == SetConstant as Raw => Set,
            tag if tag == SetVoid as Raw => Set,
            // Unify instructions.
            tag if tag == UnifyVariable as Raw => Uni,
            tag if tag == UnifyValue as Raw => Uni,
            tag if tag == UnifyLocalValue as Raw => Uni,
            tag if tag == UnifyConstant as Raw => Uni,
            tag if tag == UnifyVoid as Raw => Uni,
            // Control instructions.
            tag if tag == Allocate as Raw => Ctl,
            tag if tag == Deallocate as Raw => Ctl,
            tag if tag == Call as Raw => Ctl,
            tag if tag == Execute as Raw => Ctl,
            tag if tag == Return as Raw => Ctl,
            tag if tag == Proceed as Raw => Ctl,
            // Choice instructions.
            tag if tag == TryMeElse as Raw => Chc,
            tag if tag == RetryMeElse as Raw => Chc,
            tag if tag == TrustMe as Raw => Chc,
            tag if tag == Tag0::Try as Raw => Chc,
            tag if tag == Tag0::Retry as Raw => Chc,
            tag if tag == Tag0::Trust as Raw => Chc,
            // Indexing instructions.
            tag if tag == SwitchOnTerm as Raw => SwO,
            tag if tag == SwitchOnConstant as Raw => SwO,
            tag if tag == SwitchOnStructure as Raw => SwO,
            // Cut instructions.
            tag if tag == CutBlock as Raw => Cut,
            tag if tag == CutNeck as Raw => Cut,
            tag if tag == GetLevel as Raw => Cut,
            tag if tag == SetLevel as Raw => Cut,
            tag if tag == CutDown as Raw => Cut,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn value(&self) -> Raw {
        self.0
    }

    pub fn into_raw(&self) -> Raw {
        self.0
    }
}

pub unsafe fn from_raw(raw: Raw) -> Insn {
    Insn(raw)
}

pub fn halt() -> Insn {
    let shift = tag::BITS + flags::BITS;
    let value = 0;
    Insn(Halt as Raw | value << shift)
}

impl From<put::Insn> for Insn {
    fn from(insn: put::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<get::Insn> for Insn {
    fn from(insn: get::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<set::Insn> for Insn {
    fn from(insn: set::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<uni::Insn> for Insn {
    fn from(insn: uni::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<ctl::Insn> for Insn {
    fn from(insn: ctl::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<chc::Insn> for Insn {
    fn from(insn: chc::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<swo::Insn> for Insn {
    fn from(insn: swo::Insn) -> Insn {
        Insn(insn.into_raw())
    }
}

impl From<cut::Insn> for Insn {
    fn from(insn: cut::Insn) -> Insn {
        Insn(insn.into_raw())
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

// mod debug {
//     use core::fmt::{self, Debug};
//
//     use super::Insn;
//     use super::swo;
//     use super::{
//         Allocate, Call, CutBlock, CutDown, CutNeck, Deallocate, Execute,
//         GetConstant, GetLevel, GetList, GetStructure, GetValue, GetVariable,
//         Halt, Proceed, PutConstant, PutList, PutStructure, PutUnsafeValue,
//         PutValue, PutVariable, Retry, RetryMeElse, Return, SetConstant,
//         SetLevel, SetLocalValue, SetValue, SetVariable, SetVoid,
//         SwitchOnConstant, SwitchOnStructure, SwitchOnTerm, Trust, TrustMe, Try,
//         TryMeElse, UnifyConstant, UnifyLocalValue, UnifyValue, UnifyVariable,
//         UnifyVoid,
//     };
//     use super::{addr, pa, rg};
//     use crate::Machine;
//     use crate::cell;
//     use crate::debug::P;
//     use crate::{arity, cell::con};
//
//     impl<'a> Debug for P<&'a Machine, Insn> {
//         fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//             let tag = self.1.tag0();
//             let mut data =
//                 self.1.value() >> (super::tag::BITS + super::flags::BITS);
//             match tag {
//                 Halt => f.debug_tuple("Halt").finish(),
//                 // Put
//                 PutVariable => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("PutVariable")
//                         .field(&v)
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 PutValue => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("PutValue")
//                         .field(&v)
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 PutUnsafeValue => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     debug_assert_eq!(v.tag(), rg::Y);
//                     f.debug_tuple("PutUnsafeValue")
//                         .field(&v)
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 PutStructure => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> con::BITS, 0);
//                     let pi = unsafe { con::pi::from_raw(data as cell::Raw) };
//                     f.debug_tuple("PutStructure")
//                         .field(&P(self.0, pi))
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 PutList => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("PutList").field(&rg::x(i)).finish()
//                 }
//                 PutConstant => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> con::BITS, 0);
//                     let c = unsafe { con::from_raw(data as cell::Raw) };
//                     f.debug_tuple("PutConstant")
//                         .field(&P(self.0, c))
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 // Get
//                 GetVariable => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("GetVariable")
//                         .field(&v)
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 GetValue => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("GetValue")
//                         .field(&v)
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 GetStructure => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> con::BITS, 0);
//                     let pi = unsafe { con::pi::from_raw(data as cell::Raw) };
//                     f.debug_tuple("GetStructure")
//                         .field(&P(self.0, pi))
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 GetList => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("GetList").field(&rg::x(i)).finish()
//                 }
//                 GetConstant => {
//                     let i = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     debug_assert_eq!(data >> con::BITS, 0);
//                     let c = unsafe { con::from_raw(data as cell::Raw) };
//                     f.debug_tuple("GetConstant")
//                         .field(&P(self.0, c))
//                         .field(&rg::x(i))
//                         .finish()
//                 }
//                 // Set
//                 SetVariable => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("SetVariable").field(&v).finish()
//                 }
//                 SetValue => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("SetValue").field(&v).finish()
//                 }
//                 SetLocalValue => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("SetLocalValue").field(&v).finish()
//                 }
//                 SetConstant => {
//                     debug_assert_eq!(data >> cell::con::BITS, 0);
//                     let c = unsafe { cell::con::from_raw(data as cell::Raw) };
//                     f.debug_tuple("SetConstant").field(&P(self.0, c)).finish()
//                 }
//                 SetVoid => {
//                     debug_assert_eq!(data >> arity::BITS, 0);
//                     let n = unsafe { arity::from_raw(data as arity::Raw) };
//                     f.debug_tuple("SetVoid").field(&*n).finish()
//                 }
//                 // Unify
//                 UnifyVariable => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("UnifyVariable").field(&v).finish()
//                 }
//                 UnifyValue => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("UnifyValue").field(&v).finish()
//                 }
//                 UnifyLocalValue => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("UnifyLocalValue").field(&v).finish()
//                 }
//                 UnifyConstant => {
//                     debug_assert_eq!(data >> cell::con::BITS, 0);
//                     let c = unsafe { cell::con::from_raw(data as cell::Raw) };
//                     f.debug_tuple("UnifyConstant").field(&P(self.0, c)).finish()
//                 }
//                 UnifyVoid => {
//                     debug_assert_eq!(data >> arity::BITS, 0);
//                     let n = unsafe { arity::from_raw(data as arity::Raw) };
//                     f.debug_tuple("UnifyVoid").field(&n).finish()
//                 }
//                 // Control
//                 Allocate => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let nop = data as rg::Raw;
//                     f.debug_tuple("Allocate").field(&nop).finish()
//                 }
//                 Deallocate => {
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("Deallocate").finish()
//                 }
//                 Call => {
//                     let pa = unsafe {
//                         let value = data & ((1 << pa::BITS) - 1);
//                         pa::from_raw(value as super::Raw)
//                     };
//                     data >>= pa::BITS;
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let nop = unsafe { data as rg::Raw };
//                     f.debug_tuple("Call")
//                         .field(&P(self.0, pa))
//                         .field(&nop)
//                         .finish()
//                 }
//                 Execute => {
//                     let pa = unsafe {
//                         let value = data & ((1 << pa::BITS) - 1);
//                         pa::from_raw(value as super::Raw)
//                     };
//                     f.debug_tuple("Execute").field(&P(self.0, pa)).finish()
//                 }
//                 Return => {
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("Return").finish()
//                 }
//                 Proceed => {
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("Proceed").finish()
//                 }
//                 // Choice
//                 TryMeElse => {
//                     debug_assert_eq!(data >> addr::BITS, 0);
//                     let l = data as addr::Raw;
//                     f.debug_tuple("TryMeElse").field(&l).finish()
//                 }
//                 RetryMeElse => {
//                     debug_assert_eq!(data >> addr::BITS, 0);
//                     let l = data as addr::Raw;
//                     f.debug_tuple("RetryMeElse").field(&l).finish()
//                 }
//                 TrustMe => {
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("TrustMe").finish()
//                 }
//                 Try => {
//                     debug_assert_eq!(data >> addr::BITS, 0);
//                     let l = data as addr::Raw;
//                     f.debug_tuple("Try").field(&l).finish()
//                 }
//                 Retry => {
//                     debug_assert_eq!(data >> addr::BITS, 0);
//                     let l = data as addr::Raw;
//                     f.debug_tuple("Retry").field(&l).finish()
//                 }
//                 Trust => {
//                     debug_assert_eq!(data >> addr::BITS, 0);
//                     let l = data as addr::Raw;
//                     f.debug_tuple("Trust").field(&l).finish()
//                 }
//                 // Indexing
//                 SwitchOnTerm => {
//                     let n = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     let v = (data & ((1 << swo::SIZE) - 1)) as usize;
//                     data >>= swo::SIZE;
//                     let c = (data & ((1 << swo::SIZE) - 1)) as usize;
//                     data >>= swo::SIZE;
//                     let l = (data & ((1 << swo::SIZE) - 1)) as usize;
//                     data >>= swo::SIZE;
//                     let s = (data & ((1 << swo::SIZE) - 1)) as usize;
//                     data >>= swo::SIZE;
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("SwitchOnTerm")
//                         .field(&n)
//                         .field(&v)
//                         .field(&c)
//                         .field(&l)
//                         .field(&s)
//                         .finish()
//                 }
//                 SwitchOnConstant => {
//                     let n = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     assert_eq!(data >> (swo::BITS - arity::BITS), 0);
//                     let idx = data as usize;
//                     f.debug_tuple("SwitchOnConstant")
//                         .field(&n)
//                         .field(&P(self.0, &self.0.strgs.cons.values[idx].1))
//                         .finish()
//                 }
//                 SwitchOnStructure => {
//                     let n = (data & ((1 << arity::BITS) - 1)) as usize;
//                     data >>= arity::BITS;
//                     assert_eq!(data >> (swo::BITS - arity::BITS), 0);
//                     let idx = data as usize;
//                     f.debug_tuple("SwitchOnStructure")
//                         .field(&n)
//                         .field(&P(self.0, &self.0.strgs.strs.values[idx].1))
//                         .finish()
//                 }
//                 // Cut
//                 CutBlock => {
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("CutBlock").finish()
//                 }
//                 CutNeck => {
//                     debug_assert_eq!(data, 0);
//                     f.debug_tuple("CutNeck").finish()
//                 }
//                 GetLevel => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("GetLevel").field(&v).finish()
//                 }
//                 SetLevel => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("SetLevel").field(&v).finish()
//                 }
//                 CutDown => {
//                     debug_assert_eq!(data >> rg::BITS, 0);
//                     let v = unsafe { rg::from_raw(data as rg::Raw) };
//                     f.debug_tuple("CutDown").field(&v).finish()
//                 }
//             }
//         }
//     }
// }

mod debug {
    use core::fmt::{self, Debug};

    use super::Insn;
    use super::{Chc, Ctl, Cut, Get, Put, Set, SwO, Uni};
    use super::{chc, ctl, cut, get, put, set, swo, uni};
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Insn> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.1.tag0() {
                super::Halt => return f.debug_tuple("Halt").finish(),
                _ => (),
            }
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

// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn validity() {
//         assert!(self::BITS <= Raw::BITS);
//         // Put & Get
//         assert!(tag::BITS + rg::BITS + arity::BITS <= self::BITS);
//         assert!(tag::BITS + con::BITS + arity::BITS <= self::BITS);
//         // Set & Unify
//         assert!(tag::BITS + rg::BITS <= self::BITS);
//         assert!(tag::BITS + con::BITS <= self::BITS);
//         assert!(tag::BITS + arity::BITS <= self::BITS);
//         // Control
//         assert!(tag::BITS + rg::BITS <= self::BITS);
//         assert!(tag::BITS + pa::BITS + rg::BITS <= self::BITS);
//         // Choice
//         assert!(tag::BITS + addr::BITS <= self::BITS);
//         // Indexing
//         assert!(tag::BITS + arity::BITS + swo::SIZE * 4 <= self::BITS);
//     }
// }
