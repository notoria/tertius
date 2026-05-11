use core::fmt::{self, Debug};

use crate::Machine;
use crate::storage::Table;

#[derive(Clone, Copy)]
pub(crate) struct P<T, U>(pub(crate) T, pub(crate) U);

// pub(crate) struct P<'a, T> {
//     pub(crate) ints: &'a [(usize, cell::con::Int)],
//     pub(crate) atoms: &'a [(usize, cell::con::Atom)],
// }

impl<'a, T: Copy> Debug for P<&'a Machine, &[T]>
where
    P<&'a Machine, T>: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.1.iter().copied().map(|t| P(self.0, t)))
            .finish()
    }
}

impl<'a, T: Copy, U> Debug for P<&'a Machine, &Table<T, U>>
where
    P<&'a Machine, T>: Debug,
    U: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.1.iter().map(|(&t, u)| (P(self.0, t), u)))
            .finish()
    }
}
