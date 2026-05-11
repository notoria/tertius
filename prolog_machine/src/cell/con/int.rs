use super::Raw;

pub const BITS: u32 = super::BITS - super::tag::BITS;

pub mod tag {
    pub const BITS: u32 = 1;

    #[cfg_attr(feature = "cell32", repr(u32))]
    #[cfg_attr(feature = "cell64", repr(u64))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Tag {
        Tiny,
        Huge,
    }
}

pub use Tag::*;
pub use tag::Tag;

pub mod tiny {
    use super::tag;

    #[cfg(feature = "cell32")]
    pub type Int = i32;
    #[cfg(feature = "cell64")]
    pub type Int = i64;

    pub mod sign {
        pub const BITS: u32 = 1;
    }

    pub const BITS: u32 = super::BITS - tag::BITS - sign::BITS;
    pub const MIN: Int = -(1 << self::BITS);
    pub const MAX: Int = (1 << self::BITS) - 1;

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn validity() {
            assert!(self::BITS <= isize::BITS);
            assert!(self::BITS <= super::super::BITS);
            assert!(self::MIN >= -(1 << self::BITS));
            assert!(self::MAX <= (1 << self::BITS) - 1);
        }

        #[test]
        fn minimum() {
            assert!(16 <= self::BITS);
        }
    }
}

// Int32: |Tag:1|Value:24|Sign:1|
// Int64: |Tag:1|Value:44|Sign:1|

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Int(Raw);

impl Int {
    pub fn tag(&self) -> Tag {
        match self.0 & ((1 << tag::BITS) - 1) {
            tag if tag == Tiny as Raw => Tiny,
            tag if tag == Huge as Raw => Huge,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn value(&self) -> Raw {
        self.0 >> tag::BITS
    }

    pub fn into_raw(self) -> Raw {
        self.0
    }

    pub fn get_tiny(&self) -> Option<tiny::Int> {
        match self.tag() {
            Tiny => {
                let shift = tiny::Int::BITS - (self::BITS - tag::BITS);
                Some((((self.0 >> tag::BITS) << shift) as tiny::Int) >> shift)
            }
            Huge => None,
        }
    }
}

pub unsafe fn from_raw(raw: Raw) -> Int {
    Int(raw)
}

// impl TryFrom<tiny::Int> for Int {
//     type Error = tiny::Int;
//     fn try_from(i: tiny::Int) -> Result<Int, Self::Error> {
//         if tiny::MIN <= i && i <= tiny::MAX {
//             let value = (i as Raw) & ((1 << (self::BITS - tag::BITS)) - 1);
//             Ok(Int(Tiny as Raw | value << tag::BITS))
//         } else {
//             Err(i)
//         }
//     }
// }

impl TryFrom<isize> for Int {
    type Error = isize;
    fn try_from(i: isize) -> Result<Int, Self::Error> {
        match tiny::Int::try_from(i) {
            Ok(value) if tiny::MIN <= value && value <= tiny::MAX => {
                let value =
                    (value as Raw) & ((1 << (self::BITS - tag::BITS)) - 1);
                Ok(Int(Tiny as Raw | value << tag::BITS))
            }
            _ => Err(i),
        }
    }
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Int;
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Int> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.1.get_tiny() {
                Some(int) => int.fmt(f),
                None => {
                    let int =
                        &self.0.strgs.ints.values[self.1.value() as usize].1;
                    fmt::Display::fmt(int, f)
                }
            }
        }
    }

    //*
    use core::cmp::Ordering;

    impl<'a> PartialOrd for P<&'a Machine, Int> {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl<'a> Ord for P<&'a Machine, Int> {
        #[allow(unused_variables)]
        fn cmp(&self, other: &Self) -> Ordering {
            match (self.1.get_tiny(), other.1.get_tiny()) {
                (Some(int0), Some(int1)) => int0.cmp(&int1),
                (Some(int0), None) => {
                    // let int0 = pl::Int::from(int0);
                    let int1 = self.0.get_int(&other.1).unwrap();
                    // int0.cmp(int1)
                    if int1.is_positive() {
                        Ordering::Less
                    } else {
                        Ordering::Greater
                    }
                }
                (None, Some(int1)) => {
                    let int0 = self.0.get_int(&self.1).unwrap();
                    // let int1 = pl::Int::from(int1);
                    // int0.cmp(&int1)
                    if int0.is_positive() {
                        Ordering::Greater
                    } else {
                        Ordering::Less
                    }
                }
                (None, None) => {
                    let int0 = self.0.get_int(&self.1).unwrap();
                    let int1 = self.0.get_int(&other.1).unwrap();
                    int0.cmp(int1)
                }
            }
        }
    }

    impl<'a> PartialEq for P<&'a Machine, Int> {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }

    impl<'a> Eq for P<&'a Machine, Int> {}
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
