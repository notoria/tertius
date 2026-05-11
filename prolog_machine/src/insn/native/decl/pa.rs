use super::Raw;
use super::addr;
use crate::{arity, system};

pub const BITS: u32 = tag::BITS + arity::BITS + addr::BITS;

pub mod tag {
    pub const BITS: u32 = 2;

    #[repr(u64)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Runtime,
        Compiled,
        Function,
    }
}

pub use Tag::*;
pub use tag::Tag;

// Pa32: |Tag:2|Arity:8|Value:24|
// Pa64: |Tag:2|Arity:8|Value:30|

/// Predicate Address.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pa(Raw);

// enum Pa {
//     // Runtime(Pi),
//     Runtime(arity::Raw, atom::Atom),
//     Function(arity::Raw, system::Function),
//     Compiled(arity::Raw, addr::Raw),
// }

impl Pa {
    pub fn arity(&self) -> crate::Arity {
        let raw = ((self.0 >> tag::BITS) & ((1 << arity::BITS) - 1)) as _;
        unsafe { arity::from_raw(raw) }
    }

    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Runtime as Raw => Runtime,
            tag if tag == Function as Raw => Function,
            tag if tag == Compiled as Raw => Compiled,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn value(&self) -> Raw {
        self.0 >> tag::BITS
    }

    pub fn into_raw(&self) -> Raw {
        self.0
    }
}

pub unsafe fn from_raw(raw: Raw) -> Pa {
    Pa(raw)
}

pub fn runtime(pi: crate::Pi) -> Pa {
    Pa(Runtime as Raw | (pi.into_raw() as Raw) << tag::BITS)
}

pub fn function(arity: crate::Arity, func: system::Function) -> Pa {
    let mut value = 0;
    value = func as Raw | value << u16::BITS;
    value = *arity as Raw | value << arity::BITS;
    Pa(Function as Raw | value << tag::BITS)
}

pub fn compiled(arity: crate::Arity, a: addr::Raw) -> Pa {
    let mut value = 0;
    value = a as Raw | value << addr::BITS;
    value = *arity as Raw | value << arity::BITS;
    Pa(Compiled as Raw | value << tag::BITS)
}

// impl From<crate::Pi> for Pa {
//     fn from(pi: crate::Pi) -> Self {
//         Pa(Runtime as Raw | (pi.into_raw() as Raw) << tag::BITS)
//     }
// }

mod debug {
    use core::fmt::{self, Debug};
    use core::mem;

    use self::cell::con::pi;
    use super::Pa;
    use super::addr;
    use super::{Compiled, Function, Runtime};
    use crate::Machine;
    use crate::debug::P;
    use crate::{arity, cell};

    impl Debug for P<&Machine, Pa> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let tag = self.1.tag();
            let mut value = self.1.value();
            match tag {
                Runtime => {
                    debug_assert_eq!(value >> pi::BITS, 0);
                    let pi = unsafe { pi::from_raw(value as cell::Raw) };
                    f.debug_tuple("Runtime").field(&P(self.0, pi)).finish()
                }
                Function => {
                    let arity = unsafe {
                        let data = value & ((1 << arity::BITS) - 1);
                        arity::from_raw(data as arity::Raw)
                    };
                    value >>= arity::BITS;
                    let func = unsafe {
                        use crate::system::Function;

                        debug_assert_eq!(value >> u16::BITS, 0);
                        let value = value as u16;
                        mem::transmute::<u16, Function>(value)
                    };
                    f.debug_tuple("Function")
                        .field(&func)
                        .field(&*arity)
                        .finish()
                }
                Compiled => {
                    let arity =
                        (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                    value >>= arity::BITS;
                    debug_assert_eq!(value >> addr::BITS, 0);
                    let p = value as addr::Raw;
                    f.debug_tuple("Compiled").field(&p).field(&arity).finish()
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::con::pi;

    #[test]
    fn validity() {
        assert!(tag::BITS + pi::BITS <= self::BITS);
        assert!(tag::BITS + arity::BITS + addr::BITS <= self::BITS);
        assert!(self::BITS <= super::super::BITS - super::super::tag::BITS);
    }
}
