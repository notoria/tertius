use super::Raw;

pub const BITS: u32 = super::BITS - super::tag::BITS;

pub mod tag {
    pub const BITS: u32 = 0;
}

// Flt32: |Tag:0|Value:26|
// Flt64: |Tag:0|Value:46|

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Flt(Raw);

impl Flt {
    pub fn value(&self) -> Raw {
        self.0
    }

    pub fn into_raw(self) -> Raw {
        self.0
    }
}

pub unsafe fn from_raw(raw: Raw) -> Flt {
    Flt(raw)
}

mod debug {
    use core::fmt::{self, Debug};

    use super::Flt;
    use crate::Machine;
    use crate::debug::P;

    impl<'a> Debug for P<&'a Machine, Flt> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let flt = &self.0.strgs.flts.values[self.1.value() as usize].1;
            fmt::Display::fmt(flt, f)
        }
    }
    //*
    use core::cmp::Ordering;

    impl<'a> PartialOrd for P<&'a Machine, Flt> {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl<'a> Ord for P<&'a Machine, Flt> {
        fn cmp(&self, other: &Self) -> Ordering {
            let flt0 = &self.0.strgs.flts.values[self.1.value() as usize].1;
            let flt1 = &self.0.strgs.flts.values[other.1.value() as usize].1;
            flt0.cmp(flt1)
        }
    }

    impl<'a> PartialEq for P<&'a Machine, Flt> {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }

    impl<'a> Eq for P<&'a Machine, Flt> {}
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
