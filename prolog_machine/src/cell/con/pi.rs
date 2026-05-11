use super::Raw;
use super::atom;
use crate::arity;

pub const BITS: u32 = atom::BITS + arity::BITS;

// Pi32: |Arity:8|Atom32:18|
// Pi64: |Arity:8|Atom64:30|

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pi(Raw);

impl Pi {
    pub fn arity(&self) -> arity::Arity {
        unsafe { arity::from_raw((self.0 & ((1 << arity::BITS) - 1)) as _) }
    }

    pub fn name(&self) -> atom::Atom {
        let value = self.0 & !((1 << arity::BITS) - 1);
        unsafe { atom::from_raw(value) }
    }

    pub(crate) fn into_con(self) -> super::Con {
        let value = super::Atom as Raw | self.0 << super::tag::BITS;
        unsafe { super::from_raw(value) }
    }

    pub fn into_raw(self) -> Raw {
        self.0
    }
}

pub unsafe fn from_raw(raw: Raw) -> Pi {
    Pi(raw)
}

impl From<(atom::Atom, arity::Arity)> for Pi {
    fn from((name, arity): (atom::Atom, arity::Arity)) -> Self {
        let mut value = 0;
        value = name.into_raw() as Raw | value << atom::BITS;
        value = *arity as Raw | value << arity::BITS;
        Pi(value)
    }
}

// impl From<Pi> for (atom::Atom, arity::Arity) {
//     fn from(pi: Pi) -> Self {
//         (pi.name(), pi.arity())
//     }
// }

mod debug {
    use core::fmt::{self, Debug};

    use super::Pi;
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Pi> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let (name, arity) = (self.1.name(), self.1.arity());
            write!(f, "{:?}/{}", P(self.0, name), *arity)
        }
    }
}

// use prolog as pl;
//
// pub fn pp(atoms: &[(usize, pl::Atom)], pi: Pi, buffer: &mut String) {
//     use core::fmt::Write;
//
//     let (name, arity) = (pi.name(), pi.arity());
//     // log::trace!(
//     //     "pp pi: 0b{:0width$b}",
//     //     pi.into_raw(),
//     //     width = (self::BITS as usize)
//     // );
//     let name = match name.get_tiny() {
//         Some(name) => name,
//         None => &*atoms[name.value() as usize].1,
//     };
//     write!(buffer, "{:?}/{}", name, arity).unwrap();
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::BITS <= Raw::BITS);
    }
}
