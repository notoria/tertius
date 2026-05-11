#![allow(dead_code)]
use super::pl;

pub(super) type Id = u32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Rg {
    X(usize),
    Y(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Wir<'term> {
    Put(Ha<'term>, Id),
    Get(Ha<'term>, Id),
    Set(Ar<'term>),
    Uni(Ar<'term>),
    Ctl(Ctl<'term>),
    Cut(Cut),
}

/// Head Argument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Ha<'term> {
    Variable(Id),
    Unsafe(Id),
    Value(Id),
    Structure((&'term pl::Atom, usize)),
    List,
    Constant(&'term pl::Constant),
}

/// Argument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Ar<'term> {
    Variable(Id), // Heap. Str/Put
    Value(Id),    // Heap. Str/Get
    Local(Id),    // From reg/stack to heap.
    Constant(&'term pl::Constant),
    Void(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Ctl<'term> {
    Allocate(usize),
    Deallocate,
    Call((&'term pl::Atom, usize), usize),
    Execute((&'term pl::Atom, usize)),
    Proceed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Cut {
    Block,
    Neck,
    Get(Rg),
    Set(Rg),
    Down(Rg),
}
