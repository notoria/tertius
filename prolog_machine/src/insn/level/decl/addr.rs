pub type Raw = u32;

const LIMIT: u32 = 30;
pub const BITS: u32 = if crate::cell::con::int::tiny::BITS <= LIMIT {
    crate::cell::con::int::tiny::BITS
} else {
    LIMIT
};
pub const MAX: self::Raw = (1 << BITS) - 1;

// Addr32: |Value:24|
// Addr64: |Value:30|

/// Predicate Address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Addr(Raw);

impl Addr {
    pub const MAX: Addr = Addr(MAX);

    pub fn into_raw(&self) -> Raw {
        self.0
    }
}

impl TryFrom<usize> for Addr {
    type Error = usize;
    fn try_from(a: usize) -> Result<Addr, usize> {
        match a {
            _ if a > MAX as usize => Err(a),
            _ => Ok(Addr(a as Raw)),
        }
    }
}

impl Deref for Addr {
    type Target = Raw;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub unsafe fn from_raw(raw: Raw) -> Addr {
    debug_assert!(raw <= MAX);
    Addr(raw)
}

use core::ops::Deref;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity() {
        assert!(self::MAX as isize <= isize::MAX);
        assert!(self::BITS <= crate::cell::con::int::tiny::BITS);
    }
}
