#![no_std]

extern crate alloc;
extern crate prolog_lexer as lexer;
extern crate prolog_term as term;

pub mod ops;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::error;
use core::fmt::{self, Debug, Display};

use lexer::Token;
use ops::{Ops, Priority, Specifier};
use term::{Atom, Constant, Int, Term};

#[derive(Debug)]
pub enum Error {
    IncompleteReduction,
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::IncompleteReduction => {
                f.debug_tuple("incomplete_reduction").finish()
            }
        }
    }
}

impl error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TermType {
    Variable,
    Float,
    Integer,
    Atom,
    Compound,
    Open,
    OpenCt,
    OpenList,
    OpenCurly,
    HtSep,
    Comma,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum XSpecifier {
    Specifier(Specifier),
    Term(Side),
    Delimiter,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct XTerm(TermType, Priority, XSpecifier, Term);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DoubleQuotes {
    Atom,
    Chars,
    Codes,
}

#[derive(Debug, Clone)]
pub struct Parser<'ops> {
    ops: &'ops Ops,
    dquotes: DoubleQuotes,
    stack: Vec<XTerm>,
}

impl<'ops> Parser<'ops> {
    pub fn new(ops: &'ops Ops, dquotes: DoubleQuotes) -> Parser<'ops> {
        let stack = Vec::new();
        Self { ops, dquotes, stack }
    }

    pub fn clear(&mut self) {
        self.stack.clear()
    }

    pub fn read_term(
        &mut self,
        mut tokens: Vec<Token>,
    ) -> (Result<Term, Error>, Vec<Token>) {
        use alloc::vec::Drain;

        let err = |tokens: Drain<_>| {
            (Err(Error::IncompleteReduction), tokens.collect())
        };
        let mut tokens = tokens.drain(..);
        loop {
            let Some(token) = tokens.next() else { return err(tokens) };
            let Ok(end) = self.shift(token, tokens.as_slice().first()) else {
                return err(tokens);
            };
            if end {
                break;
            }
        }
        let Some(xterm) = self.stack.pop() else { return err(tokens) };
        if !self.stack.is_empty() {
            self.stack.push(xterm);
            return err(tokens);
        }
        match xterm {
            XTerm(_, _, XSpecifier::Delimiter, _) => err(tokens),
            XTerm(
                TermType::Variable
                | TermType::Float
                | TermType::Integer
                | TermType::Atom
                | TermType::Compound,
                _,
                _,
                term,
            ) => (Ok(term), tokens.collect()),
            _ => err(tokens),
        }
    }

    fn reduce(&mut self, p: usize) {
        if self.stack.len() < 2 {
            return;
        }
        loop {
            if let Some(t0) = self.stack.pop() {
                if let Some(t1) = self.stack.pop() {
                    if let Some(t2) = self.stack.pop() {
                        match (&t0, &t1, &t2) {
                            (
                                XTerm(_, p0, XSpecifier::Term(_), _),
                                XTerm(
                                    TermType::HtSep,
                                    p1,
                                    XSpecifier::Delimiter,
                                    Term::Atomic(Constant::Atom(atom)),
                                ),
                                XTerm(_, p2, XSpecifier::Term(side), _),
                            ) if *p1 == 1000
                                && self.ops.get(atom).is_some() =>
                            {
                                let ops = self.ops.get(atom).unwrap();
                                let (spec, p1) = (&ops[0].0, &ops[0].1);
                                match validate_zfz(
                                    p, *spec, *p0, *p1, *p2, *side,
                                ) {
                                    Some(side) => {
                                        let args = vec![t2.3, t0.3];
                                        let term = XTerm(
                                            TermType::Compound,
                                            *p1,
                                            XSpecifier::Term(side),
                                            Term::Compound(
                                                Atom::clone(atom),
                                                args,
                                            ),
                                        );
                                        self.stack.push(term);
                                        continue;
                                    }
                                    None => (),
                                }
                            }
                            (
                                XTerm(_, p0, XSpecifier::Term(_), _),
                                XTerm(
                                    TermType::Atom | TermType::Comma,
                                    p1,
                                    XSpecifier::Specifier(spec),
                                    Term::Atomic(Constant::Atom(atom)),
                                ),
                                XTerm(_, p2, XSpecifier::Term(side), _),
                            ) => {
                                match validate_zfz(
                                    p, *spec, *p0, *p1, *p2, *side,
                                ) {
                                    Some(side) => {
                                        let args = vec![t2.3, t0.3];
                                        let term = XTerm(
                                            TermType::Compound,
                                            *p1,
                                            XSpecifier::Term(side),
                                            Term::Compound(
                                                Atom::clone(atom),
                                                args,
                                            ),
                                        );
                                        self.stack.push(term);
                                        continue;
                                    }
                                    None => (),
                                }
                            }
                            _ => (),
                        }
                        self.stack.push(t2);
                    }
                    match (&t0, &t1) {
                        (
                            XTerm(
                                TermType::Atom,
                                p0,
                                XSpecifier::Specifier(spec),
                                Term::Atomic(Constant::Atom(atom)),
                            ),
                            XTerm(_, p1, XSpecifier::Term(side), _),
                        ) => match validate_zf(p, *spec, *p0, *p1, *side) {
                            Some(side) => {
                                let term = XTerm(
                                    TermType::Compound,
                                    *p0,
                                    XSpecifier::Term(side),
                                    Term::Compound(
                                        Atom::clone(atom),
                                        vec![t1.3],
                                    ),
                                );
                                self.stack.push(term);
                                continue;
                            }
                            None => (),
                        },
                        (
                            XTerm(_, p0, XSpecifier::Term(side), _),
                            XTerm(
                                TermType::Atom,
                                p1,
                                XSpecifier::Specifier(spec),
                                Term::Atomic(Constant::Atom(atom)),
                            ),
                        ) => match validate_fz(p, *spec, *p0, *side, *p1) {
                            Some(side) => {
                                let term = XTerm(
                                    TermType::Compound,
                                    *p1,
                                    XSpecifier::Term(side),
                                    Term::Compound(
                                        Atom::clone(atom),
                                        vec![t0.3],
                                    ),
                                );
                                self.stack.push(term);
                                continue;
                            }
                            None => (),
                        },
                        _ => (),
                    }
                    self.stack.push(t1);
                }
                self.stack.push(t0);
            }
            break;
        }
    }

    fn shift(
        &mut self,
        token: Token,
        lookahead: Option<&Token>,
    ) -> Result<bool, Error> {
        match token {
            Token::Variable(v) => {
                let term = XTerm(
                    TermType::Variable,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Variable(v),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::Float(f0) => {
                let f = match self.stack.last() {
                    Some(XTerm(TermType::Atom, _, xspec, atom))
                        if &**atom.name().unwrap() == "-" =>
                    {
                        match xspec {
                            XSpecifier::Specifier(
                                Specifier::FX | Specifier::FY,
                            )
                            | XSpecifier::Term(_) => {
                                let _ = self.stack.pop().unwrap();
                                -f0
                            }
                            XSpecifier::Specifier(
                                Specifier::XFX
                                | Specifier::XFY
                                | Specifier::YFX
                                | Specifier::XF
                                | Specifier::YF,
                            ) => match self.stack.iter().rev().nth(1) {
                                Some(XTerm(
                                    TermType::Atom,
                                    _,
                                    XSpecifier::Specifier(_),
                                    _,
                                )) => {
                                    let _ = self.stack.pop().unwrap();
                                    -f0
                                }
                                Some(XTerm(
                                    TermType::Atom
                                    | TermType::Float
                                    | TermType::Integer
                                    | TermType::Variable
                                    | TermType::Compound,
                                    ..,
                                )) => f0,
                                _ => {
                                    let _ = self.stack.pop().unwrap();
                                    -f0
                                }
                            },
                            _ => f0,
                        }
                    }
                    _ => f0,
                };
                let term = XTerm(
                    TermType::Float,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Flt(f)),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::Integer(n0) => {
                let n = match self.stack.last() {
                    Some(XTerm(TermType::Atom, _, xspec, atom))
                        if &**atom.name().unwrap() == "-" =>
                    {
                        match xspec {
                            XSpecifier::Specifier(
                                Specifier::FX | Specifier::FY,
                            )
                            | XSpecifier::Term(_) => {
                                let _ = self.stack.pop().unwrap();
                                -n0
                            }
                            XSpecifier::Specifier(
                                Specifier::XFX
                                | Specifier::XFY
                                | Specifier::YFX
                                | Specifier::XF
                                | Specifier::YF,
                            ) => match self.stack.iter().rev().nth(1) {
                                Some(XTerm(
                                    TermType::Atom,
                                    _,
                                    XSpecifier::Specifier(_),
                                    _,
                                )) => {
                                    let _ = self.stack.pop().unwrap();
                                    -n0
                                }
                                Some(XTerm(
                                    TermType::Atom
                                    | TermType::Float
                                    | TermType::Integer
                                    | TermType::Variable
                                    | TermType::Compound,
                                    ..,
                                )) => n0,
                                _ => {
                                    let _ = self.stack.pop().unwrap();
                                    -n0
                                }
                            },
                            _ => n0,
                        }
                    }
                    _ => n0,
                };
                let term = XTerm(
                    TermType::Integer,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Int(n)),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::Atom(atom) => {
                self.shift_name(atom, lookahead);
                Ok(false)
            }
            Token::DoubleQuotedList(l) => {
                self.shift_double_quoted_list(l);
                Ok(false)
            }
            Token::Open => {
                let term = XTerm(
                    TermType::Open,
                    Priority::try_from(1300).unwrap(),
                    XSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("("))),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::OpenCt => {
                let term = XTerm(
                    TermType::OpenCt,
                    Priority::try_from(1300).unwrap(),
                    XSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("("))),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::Close => {
                if !self.reduce_compound()? {
                    // Reduce brackets if it's not possible to reduce a
                    // compound term.
                    self.reduce_brackets()?
                }
                Ok(false)
            }
            Token::OpenList => {
                let term = XTerm(
                    TermType::OpenList,
                    Priority::try_from(1300).unwrap(),
                    XSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("["))),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::CloseList => {
                self.reduce_list()?;
                Ok(false)
            }
            Token::OpenCurly => {
                let term = XTerm(
                    TermType::OpenCurly,
                    Priority::try_from(1300).unwrap(),
                    XSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("{"))),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::CloseCurly => {
                self.reduce_curly()?;
                Ok(false)
            }
            Token::HtSep => {
                self.reduce(1000);
                if let Some(ops) = self.ops.get("|") {
                    let mut reduce = true;
                    for xterm in self.stack.iter().rev() {
                        match xterm {
                            XTerm(TermType::OpenCt | TermType::Open, ..) => {
                                break;
                            }
                            XTerm(TermType::OpenList, ..) => {
                                reduce = false;
                                break;
                            }
                            _ => (),
                        }
                    }
                    if reduce {
                        self.reduce(ops[0].1.into());
                    }
                }
                let term = XTerm(
                    TermType::HtSep,
                    Priority::try_from(1000).unwrap(),
                    XSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("|"))),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::Comma => {
                self.reduce(1000);
                let term = XTerm(
                    TermType::Comma,
                    Priority::try_from(1000).unwrap(),
                    XSpecifier::Specifier(Specifier::XFY),
                    Term::Atomic(Constant::Atom(Atom::from(","))),
                );
                self.stack.push(term);
                Ok(false)
            }
            Token::End => {
                self.reduce(1400);
                Ok(true)
            }
        }
    }

    fn shift_name(&mut self, atom: Atom, lookahead: Option<&Token>) {
        match self.ops.get(&atom) {
            None => {
                let term = XTerm(
                    TermType::Atom,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(atom)),
                );
                self.stack.push(term)
            }
            Some(ops) if ops.len() == 1 => {
                // let op = ops[0];
                // self.reduce(op.1.into());
                // let term = XTerm(
                //     TermType::Atom,
                //     op.1,
                //     XSpecifier::Specifier(op.0),
                //     Term::Atomic(Constant::Atom(atom)),
                // );
                // self.stack.push(term)
                // Solve: `?- X = \(!;!).` which should be a syntax error.
                let op = ops[0];
                let term = match (lookahead, op.0) {
                    (Some(Token::OpenCt), Specifier::FX | Specifier::FY) => {
                        XTerm(
                            TermType::Atom,
                            Priority::try_from(0).unwrap(),
                            XSpecifier::Term(Side::Right),
                            Term::Atomic(Constant::Atom(atom)),
                        )
                    }
                    _ => {
                        self.reduce(op.1.into());
                        XTerm(
                            TermType::Atom,
                            op.1,
                            XSpecifier::Specifier(op.0),
                            Term::Atomic(Constant::Atom(atom)),
                        )
                    }
                };
                self.stack.push(term)
            }
            Some(ops) if ops.len() == 2 => {
                if let Some(Token::OpenCt) = lookahead {
                    self.reduce(ops[1].1.into());
                    let term = XTerm(
                        TermType::Atom,
                        ops[1].1,
                        XSpecifier::Specifier(ops[1].0),
                        Term::Atomic(Constant::Atom(atom)),
                    );
                    self.stack.push(term);
                    return;
                }
                // if !self.stack.is_empty() {
                //     self.reduce(ops[1].1.into()); // In or Post
                // }
                // match self.stack.last() {
                //     Some(XTerm(_, _, XSpecifier::Term(_), _)) => {
                //         let term = XTerm(
                //             TermType::Atom,
                //             ops[1].1,
                //             XSpecifier::Specifier(ops[1].0),
                //             Term::Atomic(Constant::Atom(atom)),
                //         );
                //         self.stack.push(term);
                //     }
                //     Some(_) | None => {
                //         let term = XTerm(
                //             TermType::Atom,
                //             ops[0].1,
                //             XSpecifier::Specifier(ops[0].0),
                //             Term::Atomic(Constant::Atom(atom)),
                //         );
                //         self.stack.push(term);
                //     }
                // }
                if !self.stack.is_empty() {
                    self.reduce(ops[1].1.into()); // In or Post
                    if let Some(XTerm(.., XSpecifier::Term(_), _)) =
                        self.stack.last()
                    {
                        let term = XTerm(
                            TermType::Atom,
                            ops[1].1,
                            XSpecifier::Specifier(ops[1].0),
                            Term::Atomic(Constant::Atom(atom)),
                        );
                        self.stack.push(term);
                        return;
                    }
                }
                let term = XTerm(
                    TermType::Atom,
                    ops[0].1,
                    XSpecifier::Specifier(ops[0].0),
                    Term::Atomic(Constant::Atom(atom)),
                );
                self.stack.push(term);
            }
            Some(ops) => panic!("{:?} {:?}", atom, ops),
        }
    }

    fn shift_double_quoted_list(&mut self, l: String) {
        match self.dquotes {
            DoubleQuotes::Atom => {
                let term = XTerm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(Atom::from(l))),
                );
                self.stack.push(term)
            }
            DoubleQuotes::Chars => {
                let dot = Atom::from(".");
                let mut list = Term::Atomic(Constant::Atom(Atom::from("[]")));
                for c in l.chars().rev() {
                    let s = String::from(c);
                    let constant = Constant::Atom(Atom::from(s));
                    let args = vec![Term::Atomic(constant), list];

                    list = Term::Compound(Atom::clone(&dot), args);
                }
                let term = XTerm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    list,
                );
                self.stack.push(term)
            }
            DoubleQuotes::Codes => {
                let dot = Atom::from(".");
                let mut list = Term::Atomic(Constant::Atom(Atom::from("[]")));
                for c in l.chars().rev() {
                    let constant = Constant::Int(Int::from(c as u32));
                    let args = vec![Term::Atomic(constant), list];

                    list = Term::Compound(Atom::clone(&dot), args);
                }
                let term = XTerm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    list,
                );
                self.stack.push(term)
            }
        }
    }

    fn reduce_compound(&mut self) -> Result<bool, Error> {
        self.reduce(1000);
        let comma = XTerm(
            TermType::Comma,
            Priority::try_from(1000).unwrap(),
            XSpecifier::Specifier(Specifier::XFY),
            Term::Atomic(Constant::Atom(Atom::from(","))),
        );
        let open_ct = XTerm(
            TermType::OpenCt,
            Priority::try_from(1300).unwrap(),
            XSpecifier::Delimiter,
            Term::Atomic(Constant::Atom(Atom::from("("))),
        );
        let mut arity = 0;
        let mut iter = self.stack.iter().rev();
        loop {
            let term = match iter.next() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match *term {
                XTerm(_, p, XSpecifier::Term(_), _) if p < 1000 => (),
                XTerm(TermType::Atom, p, _, _) if p > 0 => (),
                _ => return Err(Error::IncompleteReduction),
            }
            arity += 1;
            let term = match iter.next() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match term {
                term if *term == comma => (),
                term if *term == open_ct => break,
                _ => return Ok(false),
            }
        }
        let term = match iter.next() {
            Some(term) => term,
            None => return Ok(false),
        };
        let atom = match term {
            XTerm(
                TermType::Atom,
                _,
                xspec,
                Term::Atomic(Constant::Atom(atom)),
            ) => match xspec {
                XSpecifier::Specifier(spec) if spec.arity() == 2 => {
                    match iter.next() {
                        Some(term) => match term {
                            XTerm(
                                TermType::Open
                                | TermType::OpenCt
                                | TermType::OpenList
                                | TermType::OpenCurly
                                | TermType::HtSep,
                                ..,
                            ) => (),
                            XTerm(_, _, XSpecifier::Specifier(_), _) => (),
                            _ => return Ok(false),
                        },
                        None => (),
                    }
                    Atom::clone(atom)
                }
                _ => Atom::clone(atom),
            },
            _ => return Ok(false),
        };
        let len = self.stack.len();
        let mut iter = self.stack.drain(len - 2 * arity - 1..).skip(2);
        let mut args = Vec::with_capacity(arity);
        loop {
            match iter.next() {
                Some(XTerm(.., term)) => args.push(term),
                None => break,
            }
            let _ = iter.next();
        }
        let term = XTerm(
            TermType::Compound,
            Priority::try_from(0).unwrap(),
            XSpecifier::Term(Side::Right),
            Term::Compound(atom, args),
        );
        drop(iter);
        self.stack.push(term);
        Ok(true)
    }

    fn reduce_brackets(&mut self) -> Result<(), Error> {
        self.reduce(1300);
        match self.stack.iter().rev().nth(1) {
            Some(XTerm(
                TermType::Open | TermType::OpenCt,
                p,
                XSpecifier::Delimiter,
                _,
            )) if *p == 1300 => {
                let term = self.stack.pop().unwrap();
                if let XSpecifier::Delimiter = term.2 {
                    return Err(Error::IncompleteReduction);
                }
                let _ = self.stack.pop();
                // Solve: `?- X = \(!;!).` which should be a syntax error.
                // if let Some(XTerm(TermType::OpenCt, ..)) = self.stack.pop() {
                //     match self.stack.last_mut() {
                //         Some(XTerm(TermType::Atom, p, spec, _)) if *p > 0 => {
                //             *p = Priority::try_from(0).unwrap();
                //             *spec = XSpecifier::Term(Side::Right);
                //         }
                //         Some(_) | None => (),
                //     }
                // }
                let term = XTerm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    term.3,
                );
                self.stack.push(term);
            }
            _ => return Err(Error::IncompleteReduction),
        }
        Ok(())
    }

    fn reduce_list(&mut self) -> Result<(), Error> {
        match self.stack.last() {
            Some(XTerm(TermType::OpenList, p, XSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let _ = self.stack.pop();
                let term = XTerm(
                    TermType::Atom,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(Atom::from("[]"))),
                );
                self.stack.push(term);
                return Ok(());
            }
            _ => (),
        }
        self.reduce(1000);
        let dot = Atom::from(".");
        let comma = XTerm(
            TermType::Comma,
            Priority::try_from(1000).unwrap(),
            XSpecifier::Specifier(Specifier::XFY),
            Term::Atomic(Constant::Atom(Atom::from(","))),
        );
        let open_list = XTerm(
            TermType::OpenList,
            Priority::try_from(1300).unwrap(),
            XSpecifier::Delimiter,
            Term::Atomic(Constant::Atom(Atom::from("["))),
        );
        let mut list = match self.stack.iter().rev().nth(1) {
            Some(XTerm(TermType::HtSep, p, XSpecifier::Delimiter, _))
                if *p == 1000 =>
            {
                let term = match self.stack.pop() {
                    Some(term) => term,
                    None => return Err(Error::IncompleteReduction),
                };
                match term {
                    XTerm(_, p, XSpecifier::Term(_), _) if p < 1000 => (),
                    XTerm(TermType::Atom, p, _, _) if p > 0 => (),
                    _ => return Err(Error::IncompleteReduction),
                }
                let _ = self.stack.pop();
                term.3
            }
            _ => Term::Atomic(Constant::Atom(Atom::from("[]"))),
        };
        loop {
            let Some(term) = self.stack.pop() else {
                return Err(Error::IncompleteReduction);
            };
            match term {
                XTerm(_, p, XSpecifier::Term(_), _) if p < 1000 => (),
                XTerm(TermType::Atom, p, _, _) if p > 0 => (),
                _ => return Err(Error::IncompleteReduction),
            }
            list = Term::Compound(Atom::clone(&dot), vec![term.3, list]);
            let Some(term) = self.stack.pop() else {
                return Err(Error::IncompleteReduction);
            };
            match term {
                term if term == comma => (),
                term if term == open_list => break,
                _ => return Err(Error::IncompleteReduction),
            }
        }
        let term = XTerm(
            TermType::Compound,
            Priority::try_from(0).unwrap(),
            XSpecifier::Term(Side::Right),
            list,
        );
        self.stack.push(term);
        Ok(())
    }

    fn reduce_curly(&mut self) -> Result<(), Error> {
        match self.stack.last() {
            Some(XTerm(TermType::OpenCurly, p, XSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let _ = self.stack.pop();
                let term = XTerm(
                    TermType::Atom,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(Atom::from("{}"))),
                );
                self.stack.push(term);
                return Ok(());
            }
            _ => (),
        }
        self.reduce(1300);
        match self.stack.iter().rev().nth(1) {
            Some(XTerm(TermType::OpenCurly, p, XSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let term = self.stack.pop().unwrap();
                if let XSpecifier::Delimiter = term.2 {
                    return Err(Error::IncompleteReduction);
                }
                match term.0 {
                    TermType::Atom
                    | TermType::Float
                    | TermType::Integer
                    | TermType::Variable
                    | TermType::Compound => (),
                    _ => return Err(Error::IncompleteReduction),
                }
                let term = XTerm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    XSpecifier::Term(Side::Right),
                    Term::Compound(Atom::from("{}"), vec![term.3]),
                );
                let _ = self.stack.pop();
                self.stack.push(term);
            }
            _ => return Err(Error::IncompleteReduction),
        }
        Ok(())
    }
}

// #[derive(Debug, Clone)]
// pub struct OldParser<'ops> {
//     ops: &'ops Ops,
//     dquotes: DoubleQuotes,
//     tokens: Vec<Token>,
//     stack: Vec<XTerm>,
// }
//
// impl<'ops> OldParser<'ops> {
//     pub fn new(
//         ops: &'ops Ops,
//         dquotes: DoubleQuotes,
//         tokens: Vec<Token>,
//     ) -> OldParser<'ops> {
//         let stack = Vec::new();
//         Self { ops, dquotes, tokens, stack }
//     }
//
//     pub fn read_term(&mut self) -> Result<Term, Error> {
//         match self.tokens.last() {
//             Some(Token::End) => (),
//             _ => return Err(Error::IncompleteReduction),
//         }
//         self.tokens.reverse();
//         while self.shift()? {}
//         self.reduce(1400);
//         match self.stack.pop() {
//             Some(xterm) => {
//                 if !self.stack.is_empty() {
//                     return Err(Error::IncompleteReduction);
//                 }
//                 match xterm {
//                     XTerm(_, _, XSpecifier::Delimiter, _) => {
//                         Err(Error::IncompleteReduction)
//                     }
//                     XTerm(
//                         TermType::Variable
//                         | TermType::Float
//                         | TermType::Integer
//                         | TermType::Atom
//                         | TermType::Compound,
//                         _,
//                         _,
//                         term,
//                     ) => Ok(term),
//                     _ => Err(Error::IncompleteReduction),
//                 }
//             }
//             None => Err(Error::IncompleteReduction),
//         }
//     }
//
//     fn reduce(&mut self, p: usize) {
//         if self.stack.len() < 2 {
//             return;
//         }
//         loop {
//             if let Some(t0) = self.stack.pop() {
//                 if let Some(t1) = self.stack.pop() {
//                     if let Some(t2) = self.stack.pop() {
//                         match (&t0, &t1, &t2) {
//                             (
//                                 XTerm(_, p0, XSpecifier::Term(_), _),
//                                 XTerm(
//                                     TermType::Atom | TermType::Comma,
//                                     p1,
//                                     XSpecifier::Specifier(spec),
//                                     Term::Atomic(Constant::Atom(atom)),
//                                 ),
//                                 XTerm(_, p2, XSpecifier::Term(side), _),
//                             ) => {
//                                 match validate_zfz(
//                                     p, *spec, *p0, *p1, *p2, *side,
//                                 ) {
//                                     Some(side) => {
//                                         let args = vec![t2.3, t0.3];
//                                         let term = XTerm(
//                                             TermType::Compound,
//                                             *p1,
//                                             XSpecifier::Term(side),
//                                             Term::Compound(
//                                                 Atom::clone(atom),
//                                                 args,
//                                             ),
//                                         );
//                                         self.stack.push(term);
//                                         continue;
//                                     }
//                                     None => (),
//                                 }
//                             }
//                             _ => (),
//                         }
//                         self.stack.push(t2);
//                     }
//                     match (&t0, &t1) {
//                         (
//                             XTerm(
//                                 TermType::Atom,
//                                 p0,
//                                 XSpecifier::Specifier(spec),
//                                 Term::Atomic(Constant::Atom(atom)),
//                             ),
//                             XTerm(_, p1, XSpecifier::Term(side), _),
//                         ) => match validate_zf(p, *spec, *p0, *p1, *side) {
//                             Some(side) => {
//                                 let term = XTerm(
//                                     TermType::Compound,
//                                     *p0,
//                                     XSpecifier::Term(side),
//                                     Term::Compound(
//                                         Atom::clone(atom),
//                                         vec![t1.3],
//                                     ),
//                                 );
//                                 self.stack.push(term);
//                                 continue;
//                             }
//                             None => (),
//                         },
//                         (
//                             XTerm(_, p0, XSpecifier::Term(side), _),
//                             XTerm(
//                                 TermType::Atom,
//                                 p1,
//                                 XSpecifier::Specifier(spec),
//                                 Term::Atomic(Constant::Atom(atom)),
//                             ),
//                         ) => match validate_fz(p, *spec, *p0, *side, *p1) {
//                             Some(side) => {
//                                 let term = XTerm(
//                                     TermType::Compound,
//                                     *p1,
//                                     XSpecifier::Term(side),
//                                     Term::Compound(
//                                         Atom::clone(atom),
//                                         vec![t0.3],
//                                     ),
//                                 );
//                                 self.stack.push(term);
//                                 continue;
//                             }
//                             None => (),
//                         },
//                         _ => (),
//                     }
//                     self.stack.push(t1);
//                 }
//                 self.stack.push(t0);
//             }
//             break;
//         }
//     }
//
//     fn shift_name(&mut self, atom: Atom) {
//         match self.ops.get(&atom) {
//             None => {
//                 let term = XTerm(
//                     TermType::Atom,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Atomic(Constant::Atom(atom)),
//                 );
//                 self.stack.push(term)
//             }
//             Some(ops) if ops.len() == 1 => {
//                 let op = ops[0];
//                 self.reduce(op.1.into());
//                 let term = XTerm(
//                     TermType::Atom,
//                     op.1,
//                     XSpecifier::Specifier(op.0),
//                     Term::Atomic(Constant::Atom(atom)),
//                 );
//                 self.stack.push(term)
//             }
//             Some(ops) if ops.len() == 2 => {
//                 match self.tokens.last() {
//                     Some(Token::OpenCt) => {
//                         self.reduce(ops[1].1.into());
//                         let term = XTerm(
//                             TermType::Atom,
//                             ops[1].1,
//                             XSpecifier::Specifier(ops[1].0),
//                             Term::Atomic(Constant::Atom(atom)),
//                         );
//                         self.stack.push(term);
//                         return;
//                     }
//                     // None => {
//                     //     let term = XTerm(
//                     //         TermType::Atom,
//                     //         ops[0].1,
//                     //         XSpecifier::Specifier(ops[0].0),
//                     //         Term::Atomic(Constant::Atom(atom)),
//                     //     );
//                     //     self.stack.push(term);
//                     //     return;
//                     // }
//                     _ => (),
//                 }
//                 if !self.stack.is_empty() {
//                     self.reduce(ops[1].1.into()); // In or Post
//                 }
//                 match self.stack.last() {
//                     Some(XTerm(_, _, XSpecifier::Term(_), _)) => {
//                         let term = XTerm(
//                             TermType::Atom,
//                             ops[1].1,
//                             XSpecifier::Specifier(ops[1].0),
//                             Term::Atomic(Constant::Atom(atom)),
//                         );
//                         self.stack.push(term);
//                     }
//                     Some(_) | None => {
//                         let term = XTerm(
//                             TermType::Atom,
//                             ops[0].1,
//                             XSpecifier::Specifier(ops[0].0),
//                             Term::Atomic(Constant::Atom(atom)),
//                         );
//                         self.stack.push(term);
//                     }
//                 }
//             }
//             Some(ops) => panic!("{:?} {:?}", atom, ops),
//         }
//     }
//
//     fn shift(&mut self) -> Result<bool, Error> {
//         match self.tokens.pop().unwrap() {
//             Token::Atom(atom) => self.shift_name(atom),
//             Token::Variable(v) => {
//                 let term = XTerm(
//                     TermType::Variable,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Variable(v),
//                 );
//                 self.stack.push(term)
//             }
//             Token::Float(f0) => {
//                 let f = match self.stack.last() {
//                     Some(XTerm(TermType::Atom, _, xspec, atom))
//                         if &**atom.name().unwrap() == "-" =>
//                     {
//                         match xspec {
//                             XSpecifier::Specifier(
//                                 Specifier::FX | Specifier::FY,
//                             )
//                             | XSpecifier::Term(_) => {
//                                 let _ = self.stack.pop().unwrap();
//                                 -f0
//                             }
//                             XSpecifier::Specifier(
//                                 Specifier::XFX
//                                 | Specifier::XFY
//                                 | Specifier::YFX,
//                             ) => match self.stack.iter().rev().nth(1) {
//                                 Some(XTerm(
//                                     TermType::Atom,
//                                     _,
//                                     XSpecifier::Specifier(_),
//                                     _,
//                                 )) => {
//                                     let _ = self.stack.pop().unwrap();
//                                     -f0
//                                 }
//                                 Some(XTerm(
//                                     TermType::Atom
//                                     | TermType::Float
//                                     | TermType::Integer
//                                     | TermType::Variable
//                                     | TermType::Compound,
//                                     ..,
//                                 )) => f0,
//                                 _ => {
//                                     let _ = self.stack.pop().unwrap();
//                                     -f0
//                                 }
//                             },
//                             _ => f0,
//                         }
//                     }
//                     _ => f0,
//                 };
//                 let term = XTerm(
//                     TermType::Float,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Atomic(Constant::Flt(f)),
//                 );
//                 self.stack.push(term)
//             }
//             Token::Integer(n0) => {
//                 let n = match self.stack.last() {
//                     Some(XTerm(TermType::Atom, _, xspec, atom))
//                         if &**atom.name().unwrap() == "-" =>
//                     {
//                         match xspec {
//                             XSpecifier::Specifier(
//                                 Specifier::FX | Specifier::FY,
//                             )
//                             | XSpecifier::Term(_) => {
//                                 let _ = self.stack.pop().unwrap();
//                                 -n0
//                             }
//                             XSpecifier::Specifier(
//                                 Specifier::XFX
//                                 | Specifier::XFY
//                                 | Specifier::YFX,
//                             ) => match self.stack.iter().rev().nth(1) {
//                                 Some(XTerm(
//                                     TermType::Atom,
//                                     _,
//                                     XSpecifier::Specifier(_),
//                                     _,
//                                 )) => {
//                                     let _ = self.stack.pop().unwrap();
//                                     -n0
//                                 }
//                                 Some(XTerm(
//                                     TermType::Atom
//                                     | TermType::Float
//                                     | TermType::Integer
//                                     | TermType::Variable
//                                     | TermType::Compound,
//                                     ..,
//                                 )) => n0,
//                                 _ => {
//                                     let _ = self.stack.pop().unwrap();
//                                     -n0
//                                 }
//                             },
//                             _ => n0,
//                         }
//                     }
//                     _ => n0,
//                 };
//                 let term = XTerm(
//                     TermType::Integer,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Atomic(Constant::Int(n)),
//                 );
//                 self.stack.push(term)
//             }
//             Token::DoubleQuotedList(l) => match self.dquotes {
//                 DoubleQuotes::Atom => {
//                     let term = XTerm(
//                         TermType::Compound,
//                         Priority::try_from(0).unwrap(),
//                         XSpecifier::Term(Side::Right),
//                         Term::Atomic(Constant::Atom(Atom::from(l))),
//                     );
//                     self.stack.push(term)
//                 }
//                 DoubleQuotes::Chars => {
//                     let dot = Atom::from(".");
//                     let mut list =
//                         Term::Atomic(Constant::Atom(Atom::from("[]")));
//                     for c in l.chars().rev() {
//                         let s = String::from(c);
//                         let constant = Constant::Atom(Atom::from(s));
//                         let args = vec![Term::Atomic(constant), list];
//
//                         list = Term::Compound(Atom::clone(&dot), args);
//                     }
//                     let term = XTerm(
//                         TermType::Compound,
//                         Priority::try_from(0).unwrap(),
//                         XSpecifier::Term(Side::Right),
//                         list,
//                     );
//                     self.stack.push(term)
//                 }
//                 DoubleQuotes::Codes => {
//                     let dot = Atom::from(".");
//                     let mut list =
//                         Term::Atomic(Constant::Atom(Atom::from("[]")));
//                     for c in l.chars().rev() {
//                         let constant = Constant::Int(Int::from(c as u32));
//                         let args = vec![Term::Atomic(constant), list];
//
//                         list = Term::Compound(Atom::clone(&dot), args);
//                     }
//                     let term = XTerm(
//                         TermType::Compound,
//                         Priority::try_from(0).unwrap(),
//                         XSpecifier::Term(Side::Right),
//                         list,
//                     );
//                     self.stack.push(term)
//                 }
//             },
//             Token::Open => {
//                 let term = XTerm(
//                     TermType::Open,
//                     Priority::try_from(1300).unwrap(),
//                     XSpecifier::Delimiter,
//                     Term::Atomic(Constant::Atom(Atom::from("("))),
//                 );
//                 self.stack.push(term)
//             }
//             Token::OpenCt => {
//                 let term = XTerm(
//                     TermType::OpenCt,
//                     Priority::try_from(1300).unwrap(),
//                     XSpecifier::Delimiter,
//                     Term::Atomic(Constant::Atom(Atom::from("("))),
//                 );
//                 self.stack.push(term)
//             }
//             Token::Close => {
//                 if !self.reduce_compound()? {
//                     // Reduce brackets if it's not possible to reduce a
//                     // compound term.
//                     self.reduce_brackets()?
//                 }
//             }
//             Token::OpenList => {
//                 let term = XTerm(
//                     TermType::OpenList,
//                     Priority::try_from(1300).unwrap(),
//                     XSpecifier::Delimiter,
//                     Term::Atomic(Constant::Atom(Atom::from("["))),
//                 );
//                 self.stack.push(term)
//             }
//             Token::CloseList => self.reduce_list()?,
//             Token::OpenCurly => {
//                 let term = XTerm(
//                     TermType::OpenCurly,
//                     Priority::try_from(1300).unwrap(),
//                     XSpecifier::Delimiter,
//                     Term::Atomic(Constant::Atom(Atom::from("{"))),
//                 );
//                 self.stack.push(term)
//             }
//             Token::CloseCurly => self.reduce_curly()?,
//             Token::HtSep => {
//                 self.reduce(1000);
//                 let term = XTerm(
//                     TermType::HtSep,
//                     Priority::try_from(1000).unwrap(),
//                     XSpecifier::Delimiter,
//                     Term::Atomic(Constant::Atom(Atom::from("|"))),
//                 );
//                 self.stack.push(term)
//             }
//             Token::Comma => {
//                 self.reduce(1000);
//                 let term = XTerm(
//                     TermType::Comma,
//                     Priority::try_from(1000).unwrap(),
//                     XSpecifier::Specifier(Specifier::XFY),
//                     Term::Atomic(Constant::Atom(Atom::from(","))),
//                 );
//                 self.stack.push(term)
//             }
//             Token::End => return Ok(false),
//         }
//         Ok(true)
//     }
//
//     fn reduce_compound(&mut self) -> Result<bool, Error> {
//         self.reduce(1000);
//         let comma = XTerm(
//             TermType::Comma,
//             Priority::try_from(1000).unwrap(),
//             XSpecifier::Specifier(Specifier::XFY),
//             Term::Atomic(Constant::Atom(Atom::from(","))),
//         );
//         let open_ct = XTerm(
//             TermType::OpenCt,
//             Priority::try_from(1300).unwrap(),
//             XSpecifier::Delimiter,
//             Term::Atomic(Constant::Atom(Atom::from("("))),
//         );
//         let mut arity = 0;
//         let mut iter = self.stack.iter().rev();
//         loop {
//             let term = match iter.next() {
//                 Some(term) => term,
//                 None => return Err(Error::IncompleteReduction),
//             };
//             match *term {
//                 XTerm(_, p, XSpecifier::Term(_), _) if p < 1000 => (),
//                 XTerm(TermType::Atom, p, _, _) if p > 0 => (),
//                 _ => return Err(Error::IncompleteReduction),
//             }
//             arity += 1;
//             let term = match iter.next() {
//                 Some(term) => term,
//                 None => return Err(Error::IncompleteReduction),
//             };
//             match term {
//                 term if *term == comma => (),
//                 term if *term == open_ct => break,
//                 _ => return Ok(false),
//             }
//         }
//         let term = match iter.next() {
//             Some(term) => term,
//             None => return Ok(false),
//         };
//         let atom = match term {
//             XTerm(
//                 TermType::Atom,
//                 _,
//                 xspec,
//                 Term::Atomic(Constant::Atom(atom)),
//             ) => match xspec {
//                 XSpecifier::Specifier(spec) if spec.arity() == 2 => {
//                     match iter.next() {
//                         Some(term) => match term {
//                             XTerm(
//                                 TermType::Open
//                                 | TermType::OpenCt
//                                 | TermType::OpenList
//                                 | TermType::OpenCurly
//                                 | TermType::HtSep,
//                                 ..,
//                             ) => (),
//                             XTerm(_, _, XSpecifier::Specifier(_), _) => (),
//                             _ => return Ok(false),
//                         },
//                         None => (),
//                     }
//                     Atom::clone(atom)
//                 }
//                 _ => Atom::clone(atom),
//             },
//             _ => return Ok(false),
//         };
//         let len = self.stack.len();
//         let mut iter = self.stack.drain(len - 2 * arity - 1..).skip(2);
//         let mut args = Vec::with_capacity(arity);
//         loop {
//             match iter.next() {
//                 Some(XTerm(.., term)) => args.push(term),
//                 None => break,
//             }
//             let _ = iter.next();
//         }
//         let term = XTerm(
//             TermType::Compound,
//             Priority::try_from(0).unwrap(),
//             XSpecifier::Term(Side::Right),
//             Term::Compound(atom, args),
//         );
//         drop(iter);
//         self.stack.push(term);
//         Ok(true)
//     }
//
//     fn reduce_brackets(&mut self) -> Result<(), Error> {
//         self.reduce(1300);
//         match self.stack.iter().rev().nth(1) {
//             Some(XTerm(
//                 TermType::Open | TermType::OpenCt,
//                 p,
//                 XSpecifier::Delimiter,
//                 _,
//             )) if *p == 1300 => {
//                 let term = self.stack.pop().unwrap();
//                 if let XSpecifier::Delimiter = term.2 {
//                     return Err(Error::IncompleteReduction);
//                 }
//                 let term = XTerm(
//                     TermType::Compound,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     term.3,
//                 );
//                 let _ = self.stack.pop();
//                 self.stack.push(term);
//             }
//             _ => return Err(Error::IncompleteReduction),
//         }
//         Ok(())
//     }
//
//     fn reduce_list(&mut self) -> Result<(), Error> {
//         match self.stack.last() {
//             Some(XTerm(TermType::OpenList, p, XSpecifier::Delimiter, _))
//                 if *p == 1300 =>
//             {
//                 let _ = self.stack.pop();
//                 let term = XTerm(
//                     TermType::Atom,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Atomic(Constant::Atom(Atom::from("[]"))),
//                 );
//                 self.stack.push(term);
//                 return Ok(());
//             }
//             _ => (),
//         }
//         self.reduce(1000);
//         let dot = Atom::from(".");
//         let comma = XTerm(
//             TermType::Comma,
//             Priority::try_from(1000).unwrap(),
//             XSpecifier::Specifier(Specifier::XFY),
//             Term::Atomic(Constant::Atom(Atom::from(","))),
//         );
//         let open_list = XTerm(
//             TermType::OpenList,
//             Priority::try_from(1300).unwrap(),
//             XSpecifier::Delimiter,
//             Term::Atomic(Constant::Atom(Atom::from("["))),
//         );
//         let mut list = match self.stack.iter().rev().nth(1) {
//             Some(XTerm(TermType::HtSep, p, XSpecifier::Delimiter, _))
//                 if *p == 1000 =>
//             {
//                 let term = match self.stack.pop() {
//                     Some(term) => term,
//                     None => return Err(Error::IncompleteReduction),
//                 };
//                 match term {
//                     XTerm(_, p, XSpecifier::Term(_), _) if p < 1000 => (),
//                     XTerm(TermType::Atom, p, _, _) if p > 0 => (),
//                     _ => return Err(Error::IncompleteReduction),
//                 }
//                 let _ = self.stack.pop();
//                 term.3
//             }
//             _ => Term::Atomic(Constant::Atom(Atom::from("[]"))),
//         };
//         loop {
//             let term = match self.stack.pop() {
//                 Some(term) => term,
//                 None => return Err(Error::IncompleteReduction),
//             };
//             match term {
//                 XTerm(_, p, XSpecifier::Term(_), _) if p < 1000 => (),
//                 XTerm(TermType::Atom, p, _, _) if p > 0 => (),
//                 _ => return Err(Error::IncompleteReduction),
//             }
//             list = Term::Compound(Atom::clone(&dot), vec![term.3, list]);
//             let term = match self.stack.pop() {
//                 Some(term) => term,
//                 None => return Err(Error::IncompleteReduction),
//             };
//             match term {
//                 term if term == comma => (),
//                 term if term == open_list => break,
//                 _ => return Err(Error::IncompleteReduction),
//             }
//         }
//         let term = XTerm(
//             TermType::Compound,
//             Priority::try_from(0).unwrap(),
//             XSpecifier::Term(Side::Right),
//             list,
//         );
//         self.stack.push(term);
//         Ok(())
//     }
//
//     fn reduce_curly(&mut self) -> Result<(), Error> {
//         match self.stack.last() {
//             Some(XTerm(TermType::OpenCurly, p, XSpecifier::Delimiter, _))
//                 if *p == 1300 =>
//             {
//                 let _ = self.stack.pop();
//                 let term = XTerm(
//                     TermType::Atom,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Atomic(Constant::Atom(Atom::from("{}"))),
//                 );
//                 self.stack.push(term);
//                 return Ok(());
//             }
//             _ => (),
//         }
//         self.reduce(1300);
//         match self.stack.iter().rev().nth(1) {
//             Some(XTerm(TermType::OpenCurly, p, XSpecifier::Delimiter, _))
//                 if *p == 1300 =>
//             {
//                 let term = self.stack.pop().unwrap();
//                 if let XSpecifier::Delimiter = term.2 {
//                     return Err(Error::IncompleteReduction);
//                 }
//                 match term.0 {
//                     TermType::Atom
//                     | TermType::Float
//                     | TermType::Integer
//                     | TermType::Variable
//                     | TermType::Compound => (),
//                     _ => return Err(Error::IncompleteReduction),
//                 }
//                 let term = XTerm(
//                     TermType::Compound,
//                     Priority::try_from(0).unwrap(),
//                     XSpecifier::Term(Side::Right),
//                     Term::Compound(Atom::from("{}"), vec![term.3]),
//                 );
//                 let _ = self.stack.pop();
//                 self.stack.push(term);
//             }
//             _ => return Err(Error::IncompleteReduction),
//         }
//         Ok(())
//     }
// }

/*
    Stack:
    |0|: term
    |1|: operator
    |2|: term
*/
fn validate_zfz(
    p: usize,
    spec: Specifier,
    p0: Priority,
    p1: Priority,
    p2: Priority,
    s2: Side,
) -> Option<Side> {
    let p = Priority::try_from(p).unwrap();
    match (p, spec, p0, p1, p2, s2) {
        (p, Specifier::XFX, p0, p1, p2, _) if p1 <= p && p2 < p1 && p0 < p1 => {
            Some(Side::Left)
        }
        (p, Specifier::YFX, p0, p1, p2, s2)
            if p1 <= p
                && (p2 < p1 || (s2 == Side::Left && p2 == p1))
                && p0 < p1 =>
        {
            Some(Side::Left)
        }
        (p, Specifier::XFY, p0, p1, p2, _) if p1 < p && p2 < p1 && p0 <= p1 => {
            Some(Side::Right)
        }
        _ => None,
    }
}

/*
    Stack:
    |0|: operator
    |1|: term
*/
fn validate_zf(
    p: usize,
    spec: Specifier,
    p0: Priority,
    p1: Priority,
    s1: Side,
) -> Option<Side> {
    let p = Priority::try_from(p).unwrap();
    match (p, spec, p0, p1, s1) {
        (_, Specifier::YF, p0, p1, side)
            if p1 < p0 || (side == Side::Left && p1 == p0) =>
        {
            Some(Side::Left)
        }
        (_, Specifier::XF, p0, p1, _) if p1 < p0 => Some(Side::Left),
        _ => None,
    }
}

/*
    Stack:
    |0|: term
    |1|: operator
*/
fn validate_fz(
    p: usize,
    spec: Specifier,
    p0: Priority,
    s0: Side,
    p1: Priority,
) -> Option<Side> {
    let p = Priority::try_from(p).unwrap();
    match (p, spec, p0, s0, p1) {
        (p, Specifier::FY, p0, _, p1) if p1 < p && p0 <= p1 => {
            Some(Side::Right)
        }
        (p, Specifier::FX, p0, _, p1) if p1 <= p && p0 < p1 => Some(Side::Left),
        _ => None,
    }
}
