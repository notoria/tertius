pub type Raw = u32;

#[cfg(feature = "cell32")]
pub const BITS: u32 = 18;
#[cfg(feature = "cell64")]
pub const BITS: u32 = 30;

pub mod len {
    #[cfg(feature = "cell32")]
    pub const BITS: u32 = 16;
    #[cfg(feature = "cell64")]
    pub const BITS: u32 = 24;
}

pub mod tag {
    #[cfg(feature = "cell32")]
    pub const BITS: u32 = 2;
    #[cfg(feature = "cell64")]
    pub const BITS: u32 = 6;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub enum Tag {
        Tiny,
        #[cfg(feature = "cell32")]
        Huge = 3,
        #[cfg(feature = "cell64")]
        Huge = 4,
    }
}

pub use Tag::*;
pub use tag::Tag;

// Atom32: |Value:16|Tag:2|
// Atom64: |Value:24|Tag:6|

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Atom(Raw);

impl Atom {
    fn len(&self) -> Option<usize> {
        // log::trace!(
        //     "atom: 0b{:0width$b}",
        //     self.0,
        //     width = (self::BITS as usize)
        // );
        // log::trace!("len: {}", (self.0 >> len::BITS) & ((1 << tag::BITS) - 1));
        match (self.0 >> (self::BITS - tag::BITS)) & ((1 << tag::BITS) - 1)
        // match (self.0 >> len::BITS) & ((1 << tag::BITS) - 1)
        {
            #[cfg(feature = "cell32")]
            len if len < 3 => Some(len as usize),
            #[cfg(feature = "cell64")]
            len if len < 4 => Some(len as usize),
            _ => None,
        }
    }

    pub fn tag(&self) -> Tag {
        match self.len() {
            Some(_) => Tiny,
            None => Huge,
        }
    }

    pub fn value(&self) -> Raw {
        self.0 & ((1 << len::BITS) - 1)
    }

    pub fn into_raw(self) -> Raw {
        self.0
    }

    pub fn as_raw(&self) -> &Raw {
        &self.0
    }

    pub fn get_tiny(&self) -> Option<&str> {
        use core::{slice, str};

        match self.tag() {
            Tiny => {
                let len = ((self.0 >> (self::BITS - tag::BITS))
                    & ((1 << tag::BITS) - 1))
                    as usize;
                // ((self.0 >> len::BITS) & ((1 << tag::BITS) - 1)) as usize;
                unsafe {
                    // let ptr = &self.0 as *const _ as *const u8;
                    let ptr = (&raw const self.0).cast::<u8>();
                    let slice = slice::from_raw_parts(ptr, len);
                    Some(str::from_utf8_unchecked(slice))
                }
            }
            Huge => None,
        }
    }
}

pub unsafe fn from_raw(raw: super::Raw) -> Atom {
    use crate::arity;

    debug_assert_eq!(raw & ((1 << arity::BITS) - 1), 0);
    Atom(((raw >> arity::BITS) & ((1 << self::BITS) - 1)) as Raw)
}

#[allow(clippy::erasing_op)]
#[allow(clippy::identity_op)]
impl<'a> TryFrom<&'a str> for Atom {
    type Error = &'a str;

    fn try_from(s: &'a str) -> Result<Atom, Self::Error> {
        match s.as_bytes() {
            &[] => {
                let len: Raw = 0;
                let value = 0
                    // | len << len::BITS;
                    | len << (self::BITS - tag::BITS);
                Ok(Atom(value))
            }
            &[b0] => {
                let len: Raw = 1;
                let value = 0
                    | (b0 as Raw) << (0 * u8::BITS)
                    // | value = len << len::BITS;
                    | len << (self::BITS - tag::BITS);
                Ok(Atom(value))
            }
            &[b0, b1] => {
                let len: Raw = 2;
                let value = 0
                    | (b0 as Raw) << (0 * u8::BITS)
                    | (b1 as Raw) << (1 * u8::BITS)
                    // | len << len::BITS;
                    | len << (self::BITS - tag::BITS);
                Ok(Atom(value))
            }
            #[cfg(feature = "cell64")]
            &[b0, b1, b2] => {
                let len: Raw = 3;
                let value = 0
                    | (b0 as Raw) << (0 * u8::BITS)
                    | (b1 as Raw) << (1 * u8::BITS)
                    | (b2 as Raw) << (2 * u8::BITS)
                    // | len << len::BITS;
                    | len << (self::BITS - tag::BITS);
                Ok(Atom(value))
            }
            _ => Err(s),
        }
    }
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Atom;
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Atom> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match self.1.get_tiny() {
                Some(name) => name,
                None => &*self.0.strgs.atoms.values[self.1.value() as usize].1,
            };
            name.fmt(f)
        }
    }

    use core::cmp::Ordering;

    impl<'a> PartialOrd for P<&'a Machine, Atom> {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl<'a> Ord for P<&'a Machine, Atom> {
        fn cmp(&self, other: &Self) -> Ordering {
            match (self.1.get_tiny(), other.1.get_tiny()) {
                (Some(atom0), Some(atom1)) => atom0.cmp(atom1),
                (Some(atom0), None) => {
                    let atom1 = &**self.0.get_atom(&other.1).unwrap();
                    atom0.cmp(atom1)
                }
                (None, Some(atom1)) => {
                    let atom0 = &**self.0.get_atom(&self.1).unwrap();
                    atom0.cmp(atom1)
                }
                (None, None) => {
                    let atom0 = self.0.get_atom(&self.1).unwrap();
                    let atom1 = self.0.get_atom(&other.1).unwrap();
                    atom0.cmp(atom1)
                }
            }
        }
    }

    impl<'a> PartialEq for P<&'a Machine, Atom> {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }

    impl<'a> Eq for P<&'a Machine, Atom> {}

    use core::ops::Deref;

    impl<'atom, 'machine: 'atom> Deref for P<&'machine Machine, &'atom Atom> {
        type Target = str;

        fn deref(&self) -> &'atom Self::Target {
            match self.1.get_tiny() {
                Some(atom) => atom,
                None => &**self.0.get_atom(self.1).unwrap(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::BITS <= Raw::BITS);
        assert!(self::BITS <= super::super::BITS);
    }

    #[test]
    fn minimum() {
        assert!(18 <= self::BITS);
    }
}
