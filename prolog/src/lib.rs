#![no_std]

pub extern crate prolog_lexer as lexer;
pub extern crate prolog_parser as parser;
pub extern crate prolog_term as term;

pub use lexer::Token;
pub use parser::ops;
pub use parser::{DoubleQuotes, Parser};
pub use term::{Atom, Flt, Int, Var};
pub use term::{Constant, Term};
