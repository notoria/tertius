pub mod flags;

use alloc::collections::BTreeMap;

pub use flags::Flags;

pub type Table<T, U> = BTreeMap<T, U>;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Read,
    Write,
}

/*
#[derive(Clone, Copy)]
pub(crate) struct Pp<T, U>(pub(crate) T, pub(crate) U);

// pub(crate) struct Pp<T> {
//     pub(crate) ints: &'a [(usize, cell::con::Int)],
//     pub(crate) atoms: &'a [(usize, cell::con::Atom)],
// }

use core::fmt;

impl<'a, 'b, T: Copy> fmt::Debug for Pp<&'a crate::Machine, &'b [T]>
where
    Pp<&'a crate::Machine, T>: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.1.iter().copied().map(|t| Pp(self.0, t)))
            .finish()
    }
}

impl<'a, 'b, T: Copy, U> fmt::Debug for Pp<&'a crate::Machine, &'b Table<T, U>>
where
    Pp<&'a crate::Machine, T>: fmt::Debug,
    U: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.1.iter().map(|(&t, u)| (Pp(self.0, t), u)))
            .finish()
    }
}
// */
