#![no_std]

extern crate alloc;
#[cfg(feature = "native")]
extern crate warren_machine;
// extern crate prolog_term as term;
// extern crate prolog_lexer as lexer;
// extern crate prolog_parser as parser;
extern crate either;
pub extern crate prolog;
pub extern crate prolog_stream as stream;
extern crate std;

pub mod arity;
pub mod cell;
pub mod cgenerator;
pub mod constants;
pub mod debug;
mod errors;
pub mod exception;
mod gcollector;
// #[path = "insn/level/mod.rs"]
// #[path = "insn/linear/mod.rs"]
pub mod insn;
pub mod machine;
pub mod storage;
pub mod system;
pub mod term;
pub mod types;

pub use self::addr::Addr;
pub use self::arity::Arity;
pub use self::cell::Cell;
pub use self::cell::addr;
pub use self::cell::con::Pi;
pub use self::insn::{Insn, Pa};
pub use self::machine::Machine;
pub use self::stream::Stream;
pub use self::types::{Flags, Mode};
