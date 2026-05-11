pub use prolog::DoubleQuotes;

use crate::arity;

// #[derive(Debug, Clone)]
// pub enum OccursCheck {
//     False,
//     True,
// }
//
// impl Default for OccursCheck {
//     fn default() -> Self {
//         OccursCheck::False
//     }
// }

#[repr(C)]
#[derive(Debug, Clone)]
pub enum Unknown {
    Error,
    Warn,
    Fail,
}

#[repr(C)]
#[derive(Debug, Clone)]
pub struct Flags {
    pub(crate) bounded: bool,
    pub(crate) max_arity: usize,
    pub double_quotes: DoubleQuotes,
    pub unknown: Unknown,
    pub occurs_check: bool,
}

impl Default for Flags {
    fn default() -> Self {
        Self {
            bounded: false,
            max_arity: arity::MAX as usize,
            double_quotes: DoubleQuotes::Chars,
            unknown: Unknown::Error,
            occurs_check: false,
        }
    }
}
