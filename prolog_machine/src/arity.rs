use core::ops::Deref;

pub(crate) mod raw {
    pub(crate) type Raw = u8;
    pub(crate) const BITS: u32 = self::Raw::BITS;
    // pub(crate) const MAX: Raw = ((1 << BITS) - 1) as Raw;
    pub(crate) const MAX: Raw = 127;

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn validity() {
            assert!(self::MAX <= self::Raw::MAX);
            assert!(self::BITS <= usize::BITS);
        }

        #[test]
        fn minimum() {
            assert!(8 <= self::MAX);
        }
    }
}

pub(crate) use raw::{BITS, MAX, Raw};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Arity(raw::Raw);

impl Arity {
    // const BITS: u32 = raw::BITS;
    pub const MAX: Arity = Arity(raw::MAX);
}

impl TryFrom<usize> for Arity {
    type Error = usize;
    fn try_from(arity: usize) -> Result<Arity, usize> {
        match arity {
            _ if arity > raw::MAX as usize => Err(arity),
            _ => Ok(Arity(arity as raw::Raw)),
        }
    }
}

impl Deref for Arity {
    type Target = raw::Raw;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub(crate) unsafe fn from_raw(raw: raw::Raw) -> Arity {
    debug_assert!(raw <= raw::MAX);
    Arity(raw)
}
