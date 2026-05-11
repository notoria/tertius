#![no_std]

extern crate alloc;
pub extern crate prolog_number as number;

pub mod visit;
pub mod visit_mut;

use alloc::boxed::Box;
// use alloc::rc::Rc;
// use alloc::sync::Arc;
use alloc::vec::Vec;
use core::mem;

pub use number::{Flt, Int};
pub use visit::Visitor;
pub use visit_mut::VisitorMut;

pub type Var = Box<str>;
pub type Atom = Box<str>;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Constant {
    Flt(Flt),
    Int(Int),
    Atom(Atom),
}

impl From<Flt> for Constant {
    fn from(flt: Flt) -> Constant {
        Constant::Flt(flt)
    }
}

impl From<Int> for Constant {
    fn from(int: Int) -> Constant {
        Constant::Int(int)
    }
}

impl From<Atom> for Constant {
    fn from(atom: Atom) -> Constant {
        Constant::Atom(atom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Term {
    Variable(Var),
    Atomic(Constant),
    Compound(Atom, Vec<Term>),
}

impl Term {
    pub fn drop(mut term: Term) {
        let mut pdl = Vec::new();
        loop {
            match term {
                Term::Variable(_) | Term::Atomic(_) => (),
                Term::Compound(.., args) => pdl.extend(args.into_iter().rev()),
            }
            term = match pdl.pop() {
                Some(term) => term,
                None => break,
            }
        }
    }

    pub fn name(&self) -> Option<&Atom> {
        match self {
            Term::Atomic(Constant::Atom(atom)) | Term::Compound(atom, _) => {
                Some(atom)
            }
            _ => None,
        }
    }

    pub fn arity(&self) -> Option<usize> {
        match self {
            Term::Variable(_) => None,
            Term::Atomic(_) => Some(0),
            Term::Compound(.., args) => Some(args.len()),
        }
    }

    pub fn functor(&self) -> Option<(Constant, usize)> {
        match self {
            Term::Variable(_) => None,
            Term::Atomic(constant) => Some((constant.clone(), 0)),
            Term::Compound(name, args) => {
                Some((Constant::Atom(Atom::clone(name)), args.len()))
            }
        }
    }

    pub fn indicator(&self) -> Option<(&Atom, usize)> {
        match self {
            Term::Variable(_) => None,
            Term::Atomic(Constant::Atom(name)) => Some((name, 0)),
            Term::Atomic(_) => None,
            Term::Compound(name, args) => Some((name, args.len())),
        }
    }

    pub fn args(&self) -> Option<&[Term]> {
        match self {
            Term::Variable(_) => None,
            Term::Atomic(_) => Some(&[]),
            Term::Compound(.., args) => Some(args),
        }
    }

    pub fn unfold_by_pi(self, pi: (&str, usize)) -> Vec<Term> {
        let mut pdl = Vec::new();
        let mut terms = Vec::new();
        let mut term = self;
        loop {
            match term {
                Term::Compound(atom, subterms)
                    if &*atom == pi.0 && subterms.len() == pi.1 =>
                {
                    pdl.extend(subterms.into_iter().rev())
                }
                term => terms.push(term),
            }
            term = match pdl.pop() {
                Some(term) => term,
                None => break,
            }
        }
        terms
    }

    pub fn unfold_by_pi_ref(&self, pi: (&str, usize)) -> Vec<&Term> {
        let mut pdl = Vec::new();
        let mut terms = Vec::new();
        let mut term = self;
        loop {
            match term {
                Term::Compound(atom, subterms)
                    if &**atom == pi.0 && subterms.len() == pi.1 =>
                {
                    pdl.extend(subterms.iter().rev())
                }
                term => terms.push(term),
            }
            term = match pdl.pop() {
                Some(term) => term,
                None => break,
            }
        }
        terms
    }

    pub fn pre_order_walk<F>(self, f: &mut F) -> Term
    where
        F: FnMut(Term) -> Term,
    {
        let mut stack = Vec::new();
        let mut pdl = Vec::new();
        pdl.push(self);
        let mut output = Vec::new();
        loop {
            match stack.last() {
                Some(&(_, arity, i)) => {
                    let len = output[i..].len();
                    if len == arity {
                        let (atom, _, _) = stack.pop().unwrap();
                        let args = output.split_off(i);
                        let term = Term::Compound(atom, args);
                        output.push(term);
                        continue;
                    } else if len > arity {
                        unreachable!()
                    }
                }
                None => (),
            }
            let term = match pdl.pop() {
                Some(term) => term,
                None => break,
            };
            match term {
                term @ (Term::Variable(_) | Term::Atomic(_)) => {
                    output.push(f(term))
                }
                Term::Compound(atom, args) => {
                    stack.push((atom, args.len(), output.len()));
                    pdl.extend(args.into_iter().rev())
                }
            }
        }
        assert!(output.len() == 1);
        output.pop().unwrap()
    }

    pub fn pre_order_iter<'a>(&'a self) -> PreOrderIter<'a> {
        PreOrderIter::new(self)
    }

    pub fn post_order_iter<'a>(&'a self) -> PostOrderIter<'a> {
        PostOrderIter::new(self)
    }
}

pub struct PreOrderIter<'term> {
    stack: Vec<&'term Term>,
}

impl<'term> PreOrderIter<'term> {
    #[allow(clippy::vec_init_then_push)]
    fn new(term: &'term Term) -> Self {
        let stack = {
            let mut vec = Vec::with_capacity(1);
            vec.push(term);
            vec
        };
        Self { stack }
    }
}

// Implementation of the pre order tree walk algorithm.
impl<'term> Iterator for PreOrderIter<'term> {
    type Item = &'term Term;

    fn next(&mut self) -> Option<Self::Item> {
        let option = self.stack.pop();
        if let Some(Term::Compound(.., args)) = option {
            self.stack.extend(args.iter().rev())
        }
        option
    }
}

pub struct PostOrderIter<'term> {
    stack: Vec<&'term Term>,
    stacks: Vec<Vec<&'term Term>>,
}

impl<'term> PostOrderIter<'term> {
    #[allow(clippy::vec_init_then_push)]
    fn new(term: &'term Term) -> Self {
        let stack = {
            let mut vec = Vec::with_capacity(1);
            vec.push(term);
            vec
        };
        let stacks = Vec::new();
        Self { stack, stacks }
    }
}

// Implementation of the post order tree walk algorithm.
impl<'term> Iterator for PostOrderIter<'term> {
    type Item = &'term Term;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            return match self.stack.pop() {
                Some(term) => {
                    if let Term::Compound(.., args) = term {
                        let new = args.iter().rev().collect();
                        self.stack.push(term);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else {
                        Some(term)
                    }
                }
                None => match self.stacks.pop() {
                    Some(stack) => {
                        self.stack = stack;
                        self.stack.pop()
                    }
                    None => None,
                },
            };
        }
    }
}
