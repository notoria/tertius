use alloc::vec::Vec;
use alloc::{format, vec};

use hashbrown::HashMap;

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity, Cell, Machine, Pa, Pi};
use crate::{addr, arity, cell};

mod control;
mod exception;
mod gcollector;

mod atom;
mod check;
mod compiler;
mod extralogical;
mod float;
mod integer;
mod istorage;
mod list;
mod miscellaneous;
mod number;
mod stream;
mod term;
mod token;

#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Function {
    // Control.
    Halt,
    Call,
    // Exception.
    Block,
    Ball,
    B,
    // Garbage collection.
    Gc,
    // Check.
    CheckVariable,
    CheckAtomic,
    CheckCompound,
    CheckNonvariable,
    CheckAcyclic,
    CheckGround,
    CheckFloat,
    CheckInteger,
    CheckAtom,
    CheckBody,
    // Extralogical.
    Identical,
    NotIdentical,
    Compare,
    Variant,
    // Subsumes,
    Sort,
    Copy,
    UniqueVariables,
    SingleVariables,
    Descendants,
    Uniques,
    Singles,
    // Compiler.
    PdbContains,
    PdbRetain,
    PdbRemove,
    PdbAssembler,
    PdbDisassembler,
    PdbRelink,
    PdbDelink,
    PdbCompile,
    // Term.
    TermLT,
    TermLE,
    TermEQ,
    TermGE,
    TermGT,
    TermNE,
    TermCompare,
    TermRst0,
    TermArg0,
    TermFunctor,
    TermUniv,
    TermFromChars,
    TermToChars,
    // Float.
    FloatChars,
    FloatAdd,
    FloatMul,
    FloatSgn,
    FloatSqr,
    // Integer.
    IntegerChars,
    IntegerAdd,
    IntegerMul,
    IntegerDdqr,
    IntegerExp,
    IntegerNrt,
    IntegerLog,
    IntegerMax,
    IntegerMin,
    IntegerGcd,
    IntegerLcm,
    IntegerAbs,
    IntegerSgn,
    IntegerShl,
    IntegerShr,
    IntegerXor,
    IntegerAnd,
    IntegerIor,
    IntegerCt1,
    IntegerMsb,
    IntegerLsb,
    // Number.
    NumberChars,
    NumberConvert,
    // Atom.
    CharCode,
    AtomChars,
    AtomConcat,
    AtomLength,
    // Stream.
    StreamFlush,
    StreamPut,
    StreamWrite,
    StreamWriteAtomic,
    StreamPeek,
    StreamGet,
    StreamRead,
    StreamAlias,
    StreamEos,
    StreamType,
    StreamOpenChars,
    StreamFromFile,
    StreamClose,
    StreamPeekByte,
    StreamPeekChar,
    StreamGetByte,
    StreamGetBytes,
    StreamGetChar,
    StreamGetChars,
    StreamPutByte,
    StreamPutBytes,
    StreamPutChar,
    StreamPutChars,
    // List.
    ListSkipMax,
    // iStorage.
    IStorageReserve,
    IStorageRelease,
    IStorageLength,
    IStorageClear,
    IStorageInsert,
    IStorageRemove,
    IStorageList,
    IStorageForward,
    // Token.
    Token,
    // Miscellaneous.
    Info,
    Arguments,
    Canonicalize,
    Library,
    Inferences,
    WallTime,
    Operator,
    Flag,
}

impl Machine {
    pub(super) fn is_body(&mut self, a0: Addr) -> Result<bool, Cell> {
        let instantiation_err = |mchn: &mut Machine| -> Cell {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("call").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((name, arity))
                }
            };
            mchn.instantiation_error(pi)
        };
        let mut goal = true;
        let mut has_ref = false;
        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => return Err(instantiation_err(self)),
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    goal = c.tag() == con::Atom;
                    return Ok(goal);
                }
                cell::Lis => return Ok(goal),
                cell::Str => (),
            }
        }
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        assert_eq!(self.h, self.heap.len());
        // post-order coloring from left to right
        {
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            // fn unmark(cell: &mut Cell) {
            //     cell::unmark(cell)
            // }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            let (mut prev, mut curr) = (root, root);
            // Marking Phase.
            'outer: loop {
                // Ascent
                '_ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if !goal {
                        break;
                    }
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            assert_eq!(a.tag(), addr::Heap);
                            let i = a.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                has_ref |= curr == i;
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let next = i;
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Con => {
                            let c = unsafe { con::from_raw(cell.value()) };
                            goal &= c.tag() == con::Atom;
                            break;
                        }
                        cell::Lis => break,
                        cell::Str => {
                            let i = cell.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                goal = false;
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            if arity != 2 {
                                break;
                            }
                            match pi.name().get_tiny() {
                                Some("," | ";" | "->") => (),
                                _ => break,
                            }
                            let next = heap[i + 1..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + 1 + j),
                                })
                                .unwrap_or(i);
                            cell::flag(&mut heap[i]);
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    // Next
                    match heap[prev].tag() {
                        cell::Lis => unreachable!(),
                        cell::Str => {
                            let cell = heap[curr];
                            match cell.tag() {
                                cell::Con if adicity(cell) > 0 => {
                                    mark(&mut heap[curr - 1])
                                    // continue 'descent
                                }
                                _ => {
                                    let (i, arity) = heap[..curr]
                                        .iter()
                                        .enumerate()
                                        .rev()
                                        .find_map(|(i, &cell)| {
                                            match cell.tag() {
                                                cell::Con => {
                                                    let arity = adicity(cell);
                                                    if arity > 0 {
                                                        Some((i, arity))
                                                    } else {
                                                        None
                                                    }
                                                }
                                                _ => None,
                                            }
                                        })
                                        .unwrap();
                                    match heap[i + 1..][..arity]
                                        .iter()
                                        .enumerate()
                                        // .skip(curr - i)
                                        .find_map(|(j, cell)| match cell {
                                            _ if !goal => None,
                                            cell if cell::is_flagged(cell) => {
                                                None
                                            }
                                            cell if is_marked(cell) => None,
                                            _ => Some(i + 1 + j),
                                        }) {
                                        Some(next) => {
                                            curr = next;
                                            break 'descent;
                                        }
                                        None => {
                                            cell::unflag(&mut heap[i]);
                                            mark(&mut heap[i]);
                                            mark(&mut heap[i - 1]);
                                            curr = i
                                            // continue 'descent
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                    // Descent
                    let hold = cell::hput(&mut heap[prev], curr).unwrap();
                    curr = prev;
                    prev = hold
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(self.h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        {
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            // fn unmark(cell: &mut Cell) {
            //     cell::mark(cell)
            // }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            let (mut prev, mut curr) = (root, root);
            // Marking Phase.
            'outer: loop {
                // Ascent
                '_ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            assert_eq!(a.tag(), addr::Heap);
                            let i = a.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let next = i;
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Con | cell::Lis => break,
                        cell::Str => {
                            let i = cell.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            if arity != 2 {
                                break;
                            }
                            match pi.name().get_tiny() {
                                Some("," | ";" | "->") => (),
                                _ => break,
                            }
                            let next = heap[i + 1..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + 1 + j),
                                })
                                .unwrap_or(i);
                            cell::flag(&mut heap[i]);
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    // Next
                    match heap[prev].tag() {
                        cell::Lis => unreachable!(),
                        cell::Str => {
                            let cell = heap[curr];
                            match cell.tag() {
                                cell::Con if adicity(cell) > 0 => {
                                    mark(&mut heap[curr - 1])
                                    // continue 'descent
                                }
                                _ => {
                                    let (i, arity) = heap[..curr]
                                        .iter()
                                        .enumerate()
                                        .rev()
                                        .find_map(|(i, &cell)| {
                                            match cell.tag() {
                                                cell::Con => {
                                                    let arity = adicity(cell);
                                                    if arity > 0 {
                                                        Some((i, arity))
                                                    } else {
                                                        None
                                                    }
                                                }
                                                _ => None,
                                            }
                                        })
                                        .unwrap();
                                    match heap[i + 1..][..arity]
                                        .iter()
                                        .enumerate()
                                        // .skip(curr - i)
                                        .find_map(|(j, cell)| match cell {
                                            cell if cell::is_flagged(cell) => {
                                                None
                                            }
                                            cell if is_marked(cell) => None,
                                            _ => Some(i + 1 + j),
                                        }) {
                                        Some(next) => {
                                            curr = next;
                                            break 'descent;
                                        }
                                        None => {
                                            cell::unflag(&mut heap[i]);
                                            mark(&mut heap[i]);
                                            mark(&mut heap[i - 1]);
                                            curr = i
                                            // continue 'descent
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                    // Descent
                    let hold = cell::hput(&mut heap[prev], curr).unwrap();
                    curr = prev;
                    prev = hold
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(self.h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        if goal {
            if has_ref { Err(instantiation_err(self)) } else { Ok(goal) }
        } else {
            Ok(goal)
        }
    }

    pub(super) fn meta_call(&mut self, mut pi: Pi) -> Result<Pi, Cell> {
        // Meta-predicates `call/N` and `$exec/N`.
        loop {
            {
                use crate::debug::P;

                let (name, arity) = (pi.name(), *pi.arity());
                let name = &*P(&*self, &name);
                match (name, arity) {
                    (name, arity) if arity > 0 && name == "call" => {
                        self.b0 = self.b
                    }
                    (name, arity) if arity > 0 && name == "$exec" => (),
                    _ => break,
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
            {
                use core::sync::atomic::Ordering as AtomicOrdering;
                if self.interrupt.load(AtomicOrdering::SeqCst)
                    && self.ball.is_empty()
                {
                    return Err(self.interruption_error(pi));
                }
            }
            let noa = (*pi.arity() - 1) as usize;
            let a = self.deref(addr::reg(0));
            let cell = *self.store(a);
            let (name, arity) = match cell.tag() {
                cell::Ref => return Err(self.instantiation_error(pi)),
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    match c.tag() {
                        con::Int | con::Flt => {
                            // let ty = self.mk_atom("callable").unwrap();
                            // return Err(self.type_error(ty, cell, pi));
                            return Ok(pi);
                        }
                        con::Atom => {
                            let name =
                                unsafe { con::atom::from_raw(c.value()) };
                            (name, 0)
                        }
                    }
                }
                cell::Lis => {
                    let name = con::Atom::try_from(".").unwrap();
                    (name, 2)
                }
                cell::Str => {
                    let i = cell.value() as usize;
                    let cell = self.heap[i];
                    debug_assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { con::from_raw(cell.value()) };
                    debug_assert_eq!(c.tag(), con::Atom);
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    (pi.name(), *pi.arity() as usize)
                }
            };
            if arity + noa > arity::MAX as usize {
                let flag = self.mk_atom("max_arity").unwrap();
                return Err(self.representation_error(flag, pi));
            }
            if noa > 0 {
                if arity == 0 {
                    // Left shift.
                    self.regs[..noa + 1].rotate_left(1);
                } else if arity > 1 {
                    // Right Shift.
                    let shift = arity - 1;
                    // self.regs[1..noa + 1 + shift].rotate_right(shift);
                    self.regs[1..][..noa + shift].rotate_right(shift);
                }
            }
            match cell.tag() {
                cell::Ref => unsafe { core::hint::unreachable_unchecked() },
                cell::Con => (),
                cell::Lis => {
                    let i = cell.value() as usize;
                    // UnifyVariable, Read mode.
                    self.regs[..arity]
                        .copy_from_slice(&self.heap[i..][..arity]);
                }
                cell::Str => {
                    let i = cell.value() as usize;
                    // UnifyVariable, Read mode.
                    self.regs[..arity]
                        .copy_from_slice(&self.heap[i + 1..][..arity]);
                }
            }
            let arity = unsafe { arity::from_raw((arity + noa) as arity::Raw) };
            pi = Pi::from((name, arity));
        }
        Ok(pi)
    }

    pub(super) fn term_to_heap(
        &mut self,
        term: prolog::Term,
    ) -> Result<
        (Cell, Vec<Cell>, HashMap<Cell, usize>, HashMap<prolog::Atom, Cell>),
        Cell,
    > {
        use prolog::{Constant, Term};

        use self::con::{atom, flt, int};

        let pi = ("call", 1); // Not nice.
        let representation_err = |mchn: &mut Machine| -> Cell {
            let flag = mchn.mk_atom("max_arity").unwrap();
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => match (|| {
                    use crate::insn::{ctl, pa};

                    let insn = mchn.code[mchn.p];
                    let crate::insn::Ctl = insn.tag() else { return None };
                    let insn = unsafe { ctl::from_raw(insn.value()) };
                    let (tag, value) = (insn.tag(), insn.value());
                    let (ctl::Call | ctl::Execute) = tag else { return None };
                    let pa =
                        unsafe { pa::from_raw(value & ((1 << pa::BITS) - 1)) };
                    mchn.address_predicate(&pa)
                })() {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                },
            };
            mchn.representation_error(flag, pi)
        };
        let resource_err = |mchn: &mut Machine, resource: &str| -> Cell {
            let resource = mchn.mk_atom(resource).unwrap();
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => match (|| {
                    use crate::insn::{ctl, pa};

                    let insn = mchn.code[mchn.p];
                    let crate::insn::Ctl = insn.tag() else { return None };
                    let insn = unsafe { ctl::from_raw(insn.value()) };
                    let (tag, value) = (insn.tag(), insn.value());
                    let (ctl::Call | ctl::Execute) = tag else { return None };
                    let pa =
                        unsafe { pa::from_raw(value & ((1 << pa::BITS) - 1)) };
                    mchn.address_predicate(&pa)
                })() {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                },
            };
            mchn.resource_error(resource, pi)
        };
        let mkflt = // mkflt
            |mchn: &mut Machine, c: prolog::Flt| -> Result<con::Flt, Cell> {
                let flt = mchn.mk_flt(c).unwrap();
                {
                    let reserve = 4 * mchn.regs.len();
                    let limit =
                        (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                    let len = mchn.strgs.flts.len();
                    if len >= limit {
                        return Err(resource_err(mchn, "float"));
                    }
                }
                Ok(flt)
            };
        let mkint = // mkint
            |mchn: &mut Machine, c: prolog::Int| -> Result<con::Int, Cell> {
                let int = mchn.mk_int(c).unwrap();
                if let con::int::Huge = int.tag() {
                    let reserve = 4 * mchn.regs.len();
                    let limit =
                        (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                    let len = mchn.strgs.ints.len();
                    if len >= limit {
                        return Err(resource_err(mchn, "integer"));
                    }
                }
                Ok(int)
            };
        let mkatom = // mkatom
            |mchn: &mut Machine, c: prolog::Atom| -> Result<con::Atom, Cell> {
                let atom = mchn.mk_atom(c).unwrap();
                if let con::atom::Huge = atom.tag() {
                    let reserve = 4 * mchn.regs.len();
                    let limit =
                        (1 << (atom::BITS - atom::tag::BITS)) - 1 - reserve;
                    let len = mchn.strgs.atoms.len();
                    if len >= limit {
                        return Err(resource_err(mchn, "atom"));
                    }
                }
                Ok(atom)
            };
        // Store the references first in depth-first order.
        let h0 = self.h;
        let mut vns: HashMap<_, Cell> = HashMap::new();
        let mut vs0 = HashMap::new();
        let cell = match term {
            Term::Variable(v) => {
                let h = self.h;
                let cell = cell::from_ref(addr::heap(h));
                self.heap.push(cell);
                self.h += 1;
                *vs0.entry(cell).or_insert(0) += 1;
                if &*v != "_" {
                    let name = prolog::Atom::from(&*v);
                    vns.insert(name, cell);
                }
                cell
            }
            Term::Atomic(c) => match c {
                Constant::Flt(c) => match mkflt(self, c) {
                    Ok(flt) => cell::from_con(con::from_flt(flt)),
                    Err(cell) => return Err(cell),
                },
                Constant::Int(c) => match mkint(self, c) {
                    Ok(int) => cell::from_con(con::from_int(int)),
                    Err(cell) => return Err(cell),
                },
                Constant::Atom(c) => match mkatom(self, c) {
                    Ok(atom) => cell::from_con(con::from_atom(atom)),
                    Err(cell) => return Err(cell),
                },
            },
            term @ Term::Compound(..) => {
                let is_compound = |term: &&Term| -> bool {
                    match term {
                        Term::Variable(_) | Term::Atomic(_) => false,
                        Term::Compound(..) => true,
                    }
                };
                let reserve = 4 * self.regs.len();
                let limit = addr::MAX as usize - reserve;
                let mut error = None;
                let mut cells = Vec::new();
                'walk: for term in term.post_order_iter() {
                    let Term::Compound(atom, args) = term else { continue };
                    let arity = args.len();
                    if arity > arity::MAX as usize {
                        error = Some(representation_err(self));
                        break 'walk;
                    }
                    let arity = Arity::try_from(arity).unwrap();
                    let h = self.h;
                    let cell = if *arity == 2 && &**atom == "." {
                        cell::from_lis(h)
                    } else {
                        let name = self.mk_atom(atom).unwrap();
                        let pi = Pi::from((name, arity));
                        let cell = cell::from_str(h + 1);
                        self.heap.push(cell);
                        self.heap.push(cell::from_pi(pi));
                        self.h += 2;
                        cell
                    };
                    let len = args.iter().filter(is_compound).count();
                    let mut iter = cells.drain(cells.len() - len..);
                    for arg in args {
                        let cell = match arg {
                            Term::Variable(v) => {
                                let cell = match vns.get(&**v) {
                                    Some(cell) => *cell,
                                    None => {
                                        let h = self.h;
                                        let cell =
                                            cell::from_ref(addr::heap(h));
                                        if &**v != "_" {
                                            let name = prolog::Atom::from(&**v);
                                            vns.insert(name, cell);
                                        }
                                        cell
                                    }
                                };
                                *vs0.entry(cell).or_insert(0) += 1;
                                cell
                            }
                            Term::Atomic(c) => match c.clone() {
                                Constant::Flt(c) => match mkflt(self, c) {
                                    Ok(flt) => {
                                        cell::from_con(con::from_flt(flt))
                                    }
                                    Err(cell) => {
                                        error = Some(cell);
                                        break 'walk;
                                    }
                                },
                                Constant::Int(c) => match mkint(self, c) {
                                    Ok(int) => {
                                        cell::from_con(con::from_int(int))
                                    }
                                    Err(cell) => {
                                        error = Some(cell);
                                        break 'walk;
                                    }
                                },
                                Constant::Atom(c) => match mkatom(self, c) {
                                    Ok(atom) => {
                                        cell::from_con(con::from_atom(atom))
                                    }
                                    Err(cell) => {
                                        error = Some(cell);
                                        break 'walk;
                                    }
                                },
                            },
                            Term::Compound(..) => iter.next().unwrap(),
                        };
                        self.heap.push(cell);
                        self.h += 1;
                    }
                    assert!(iter.next().is_none());
                    drop(iter);
                    cells.push(cell);
                    if self.h >= limit {
                        self.h = h0;
                        self.heap.truncate(h0);
                        error = Some(resource_err(self, "memory"));
                        break 'walk;
                    }
                }
                Term::drop(term);
                if let Some(cell) = error {
                    return Err(cell);
                }
                assert!(cells.len() == 1);
                cells.pop().unwrap()
            }
        };
        let mut vs = Vec::with_capacity(vs0.len());
        {
            use core::ops::ControlFlow;

            let h = self.h;
            self.heap.push(cell);
            self.h += 1;
            let _ = self.post_order_path(addr::heap(h), |side| {
                use either::Either;

                match side {
                    Either::Left(a) => {
                        let cell = cell::from_ref(a);
                        vs.push(cell);
                    }
                    Either::Right(_) => (),
                }
                ControlFlow::Continue(())
            });
            self.h = h;
            self.heap.truncate(h);
        }
        Ok((cell, vs, vs0, vns))
    }

    // Warning: Calling this with cyclic term will exhaust the memory and
    // crash the machine.
    pub(super) fn term_from_heap(&mut self, a0: Addr) -> prolog::Term {
        use prolog::{Constant, Term, Var};

        let ss = |start, size| start..start + size;
        let mut stack = Vec::new();
        let mut pdl = vec![a0];
        let mut output = Vec::new();
        let mut visited = HashMap::new();
        let mut id = 0;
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
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    let term = match visited.get(&a).cloned() {
                        Some(v) => Term::Variable(v),
                        None => {
                            let v = Var::from(format!("_{}", id));
                            id += 1;
                            visited.insert(a, v.clone());
                            Term::Variable(v)
                        }
                    };
                    output.push(term)
                }
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    let c = match c.tag() {
                        con::Flt => {
                            let flt = unsafe { con::flt::from_raw(c.value()) };
                            let flt = self.get_flt(&flt).unwrap();
                            let c = prolog::Flt::clone(flt);
                            Constant::from(c)
                        }
                        con::Int => {
                            let int = unsafe { con::int::from_raw(c.value()) };
                            let c = match int.get_tiny() {
                                Some(int) => prolog::Int::from(int),
                                None => {
                                    let int = self.get_int(&int).unwrap();
                                    prolog::Int::clone(int)
                                }
                            };
                            Constant::from(c)
                        }
                        con::Atom => {
                            let atom =
                                unsafe { con::atom::from_raw(c.value()) };
                            let c = match atom.get_tiny() {
                                Some(atom) => prolog::Atom::from(atom),
                                None => {
                                    let atom = self.get_atom(&atom).unwrap();
                                    prolog::Atom::clone(atom)
                                }
                            };
                            Constant::from(c)
                        }
                    };
                    let term = Term::Atomic(c);
                    output.push(term)
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    let name = prolog::Atom::from(".");
                    let arity = 2;
                    stack.push((name, arity, output.len()));
                    pdl.extend(ss(i, arity).map(addr::heap).rev())
                }
                cell::Str => {
                    let i = cell.value() as usize;
                    let cell = self.heap[i];
                    debug_assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { con::from_raw(cell.value()) };
                    debug_assert_eq!(c.tag(), con::Atom);
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    let atom = pi.name();
                    let name = match atom.get_tiny() {
                        Some(atom) => prolog::Atom::from(atom),
                        None => {
                            prolog::Atom::clone(self.get_atom(&atom).unwrap())
                        }
                    };
                    let arity = *pi.arity() as usize;
                    stack.push((name, arity, output.len()));
                    pdl.extend(ss(i + 1, arity).map(addr::heap).rev())
                }
            }
        }
        assert!(output.len() == 1);
        output.pop().unwrap()
    }

    #[allow(unreachable_patterns)]
    pub fn function(&mut self, func: Function) -> Option<Pa> {
        use Function::*;

        match func {
            Halt => control::halt(self),
            Call => control::call(self),
            // Exceptionn.
            Block => exception::block(self),
            Ball => exception::ball(self),
            B => exception::b(self),
            // Garbage collection.
            Gc => gcollector::run(self),
            // Check.
            CheckVariable => check::variable(self),
            CheckAtomic => check::atomic(self),
            CheckCompound => check::compound(self),
            CheckNonvariable => check::nonvariable(self),
            CheckAcyclic => check::acyclic(self),
            CheckGround => check::ground(self),
            CheckFloat => check::float(self),
            CheckInteger => check::integer(self),
            CheckAtom => check::atom(self),
            CheckBody => check::body(self),
            // Extralogical.
            Identical => extralogical::identical(self),
            NotIdentical => extralogical::not_identical(self),
            Compare => extralogical::compare(self),
            Variant => extralogical::variant(self),
            // Subsumes => extralogical::subsumes(self),
            Sort => extralogical::sort(self),
            Copy => extralogical::copy(self),
            UniqueVariables => extralogical::unique_variables(self),
            SingleVariables => extralogical::single_variables(self),
            Descendants => extralogical::descendants(self),
            Uniques => extralogical::uniques(self),
            Singles => extralogical::singles(self),
            // Compiler.
            PdbContains => compiler::contains(self),
            PdbRetain => compiler::retain(self),
            PdbAssembler => compiler::assemble(self),
            PdbDisassembler => compiler::disassemble(self),
            PdbRemove => compiler::remove(self),
            PdbRelink => compiler::relink(self),
            PdbDelink => compiler::delink(self),
            PdbCompile => compiler::predicates_from_clauses(self),
            // Term.
            TermLT => term::lt(self),
            TermLE => term::le(self),
            TermEQ => term::eq(self),
            TermGE => term::ge(self),
            TermGT => term::gt(self),
            TermNE => term::ne(self),
            TermCompare => term::compare(self),
            TermRst0 => term::rst0(self),
            TermArg0 => term::arg0(self),
            TermFunctor => term::functor(self),
            TermUniv => term::univ(self),
            TermFromChars => term::from_chars(self),
            TermToChars => term::to_chars(self),
            // Float.
            FloatChars => float::chars(self),
            FloatAdd => float::add(self),
            FloatMul => float::mul(self),
            FloatSgn => float::sgn(self),
            FloatSqr => float::sqr(self),
            // Integer.
            IntegerChars => integer::chars(self),
            IntegerAdd => integer::add(self),
            IntegerMul => integer::mul(self),
            IntegerDdqr => integer::ddqr(self),
            IntegerExp => integer::exp(self),
            IntegerNrt => integer::nrt(self),
            IntegerLog => integer::log(self),
            IntegerMax => integer::max(self),
            IntegerMin => integer::min(self),
            IntegerGcd => integer::gcd(self),
            IntegerLcm => integer::lcm(self),
            IntegerAbs => integer::abs(self),
            IntegerSgn => integer::sgn(self),
            IntegerShl => integer::shl(self),
            IntegerShr => integer::shr(self),
            IntegerXor => integer::xor(self),
            IntegerAnd => integer::and(self),
            IntegerIor => integer::ior(self),
            IntegerCt1 => integer::ct1(self),
            IntegerMsb => integer::msb(self),
            IntegerLsb => integer::lsb(self),
            // Number.
            NumberChars => number::chars(self),
            NumberConvert => number::convert(self),
            // Atom.
            CharCode => atom::char_code(self),
            AtomChars => atom::chars(self),
            AtomConcat => atom::concat(self),
            AtomLength => atom::len(self),
            // Stream.
            StreamFlush => stream::flush(self),
            StreamPut => stream::put(self),
            StreamWrite => stream::write_term(self),
            StreamWriteAtomic => stream::write_atomic(self),
            StreamPeek => stream::peek(self),
            StreamGet => stream::get(self),
            StreamRead => stream::read_term(self),
            StreamAlias => stream::alias(self),
            StreamEos => stream::eos(self),
            StreamType => stream::r#type(self),
            StreamOpenChars => stream::open_with_chars(self),
            StreamFromFile => stream::from_file(self),
            StreamClose => stream::close(self),
            StreamPeekByte => stream::peek_byte(self),
            StreamPeekChar => stream::peek_char(self),
            StreamGetByte => stream::get_byte(self),
            StreamGetBytes => stream::get_bytes(self),
            StreamGetChar => stream::get_char(self),
            StreamGetChars => stream::get_chars(self),
            StreamPutByte => stream::put_byte(self),
            StreamPutBytes => stream::put_bytes(self),
            StreamPutChar => stream::put_char(self),
            StreamPutChars => stream::put_chars(self),
            // List.
            ListSkipMax => list::skip_max(self),
            // iStorage.
            IStorageReserve => istorage::reserve(self),
            IStorageRelease => istorage::release(self),
            IStorageLength => istorage::len(self),
            IStorageClear => istorage::clear(self),
            IStorageInsert => istorage::insert(self),
            IStorageRemove => istorage::remove(self),
            IStorageList => istorage::list(self),
            IStorageForward => istorage::forward(self),
            // Token.
            Token => token::from_chars(self),
            // Miscellaneous.
            Info => miscellaneous::info(self),
            Arguments => miscellaneous::args(self),
            Canonicalize => miscellaneous::canonicalize(self),
            Library => miscellaneous::library(self),
            Inferences => miscellaneous::inferences(self),
            WallTime => miscellaneous::wall_time(self),
            Operator => miscellaneous::operator(self),
            Flag => miscellaneous::flag(self),
            // func => unimplemented!("{:?}", func),
        }
    }

    pub fn map(&mut self) -> HashMap<Pi, Pa> {
        use Function::*;

        use crate::insn::pa;

        let mut map = HashMap::new();
        let mut insert = |name0, arity, function| {
            let name = self.mk_atom(name0).unwrap();
            let arity = Arity::try_from(arity).unwrap();
            let option = map
                .insert(Pi::from((name, arity)), pa::function(arity, function));
            if option.is_some() {
                log::warn!("Overwriting {:?}/{}", name0, *arity)
            }
        };

        // Control
        insert("$halt", 1, Halt);

        // Exception
        // insert("$put_block", 1, exception::put_block);
        // insert("$get_block", 1, exception::get_block);
        // insert("$clean_block", 1, exception::clean_block);
        // insert("$put_ball", 1, exception::put_ball);
        // insert("$get_ball", 1, exception::get_ball);
        // insert("$erase_ball", 0, exception::erase_ball);
        // insert("$put_b", 1, exception::put_b);
        // insert("$get_b", 1, exception::get_b);
        insert("$block", 2, Block);
        insert("$ball", 2, Ball);
        insert("$b", 2, B);

        // GC
        insert("$gc", 0, Gc);

        // What is the minimal set of predicates to have an interesting machine?

        // Check
        insert("$variable", 1, CheckVariable);
        insert("$atomic", 1, CheckAtomic);
        insert("$compound", 1, CheckCompound);
        insert("$nonvariable", 1, CheckNonvariable);
        insert("$acyclic", 1, CheckAcyclic);
        insert("$ground", 1, CheckGround);
        insert("$float", 1, CheckFloat);
        insert("$integer", 1, CheckInteger);
        insert("$atom", 1, CheckAtom);
        insert("$body", 1, CheckBody);
        // Extralogical
        insert("==", 2, Identical);
        insert("\\==", 2, NotIdentical);
        insert("$compare", 5, Compare);
        insert("$variant", 2, Variant);
        // insert("$subsumes", 2, Subsumes);
        insert("$sort", 3, Sort);
        insert("$copy", 2, Copy);
        insert("$unique_variables", 2, UniqueVariables);
        insert("$single_variables", 2, SingleVariables);
        insert("$descendants", 2, Descendants);
        insert("$uniques", 2, Uniques);
        insert("$singles", 2, Singles);

        // Compiler
        insert("$pdb_contains", 1, PdbContains);
        insert("$pdb_retain", 1, PdbRetain);
        insert("$pdb_assemble", 2, PdbAssembler);
        insert("$pdb_disassemble", 2, PdbDisassembler);
        insert("$pdb_relink", 0, PdbRelink);
        insert("$pdb_delink", 0, PdbDelink);
        insert("$pdb_remove", 1, PdbRemove);
        insert("$pdb_compile", 1, PdbCompile);

        // Term
        insert("@<", 2, TermLT);
        insert("@=<", 2, TermLE);
        insert("@=", 2, TermEQ);
        insert("@>=", 2, TermGE);
        insert("@>", 2, TermGT);
        insert("@\\=", 2, TermNE);
        insert("$term_compare", 5, TermCompare);
        insert("$term_rst0", 3, TermRst0);
        insert("$term_arg0", 4, TermArg0);
        insert("$term_functor", 3, TermFunctor);
        // insert("$term_univ", 2, TermUniv);
        insert("$term_univ", 3, TermUniv);
        insert("$term_from_chars", 6, TermFromChars);
        insert("$term_to_chars", 8, TermToChars);
        // Float
        insert("$float_chars", 2, FloatChars);
        insert("$float_add", 3, FloatAdd);
        insert("$float_mul", 3, FloatMul);
        insert("$float_sgn", 2, FloatSgn);
        insert("$float_sqr", 2, FloatSqr);
        // Integer
        insert("$integer_chars", 2, IntegerChars);
        insert("$integer_add", 3, IntegerAdd);
        insert("$integer_mul", 3, IntegerMul);
        insert("$integer_ddqr", 5, IntegerDdqr);
        insert("$integer_exp", 3, IntegerExp);
        insert("$integer_nrt", 4, IntegerNrt);
        insert("$integer_log", 4, IntegerLog);
        insert("$integer_max", 3, IntegerMax);
        insert("$integer_min", 3, IntegerMin);
        insert("$integer_gcd", 3, IntegerGcd);
        insert("$integer_lcm", 3, IntegerLcm);
        insert("$integer_abs", 2, IntegerAbs);
        insert("$integer_sgn", 2, IntegerSgn);
        insert("$integer_shl", 3, IntegerShl);
        insert("$integer_shr", 3, IntegerShr);
        insert("$integer_xor", 3, IntegerXor);
        insert("$integer_and", 3, IntegerAnd);
        insert("$integer_ior", 3, IntegerIor);
        insert("$integer_ct1", 2, IntegerCt1);
        insert("$integer_msb", 2, IntegerMsb);
        insert("$integer_lsb", 2, IntegerLsb);
        // Number
        insert("$number_chars", 2, NumberChars);
        insert("$number_convert", 3, NumberConvert);
        // Atom
        insert("$char_code", 2, CharCode);
        insert("$atom_chars", 2, AtomChars);
        insert("$atom_concat", 3, AtomConcat);
        insert("$atom_length", 2, AtomLength);
        // Stream
        insert("$stream_flush", 1, StreamFlush);
        insert("$stream_put", 3, StreamPut);
        insert("$stream_write", 7, StreamWrite);
        insert("$write_atomic", 2, StreamWriteAtomic);
        insert("$stream_peek", 3, StreamPeek);
        insert("$stream_get", 3, StreamGet);
        insert("$stream_read", 5, StreamRead);
        insert("$stream_alias", 2, StreamAlias);
        insert("$stream_eos", 3, StreamEos);
        insert("$stream_type", 2, StreamType);
        insert("$open_with_chars", 7, StreamOpenChars);
        insert("$stream_from_file", 7, StreamFromFile);
        insert("$stream_close", 2, StreamClose);
        insert("$peek_byte", 2, StreamPeekByte);
        insert("$peek_char", 2, StreamPeekChar);
        insert("$get_byte", 2, StreamGetByte);
        insert("$get_bytes", 4, StreamGetBytes);
        insert("$get_char", 2, StreamGetChar);
        insert("$get_chars", 4, StreamGetChars);
        insert("$put_byte", 2, StreamPutByte);
        insert("$put_bytes", 2, StreamPutBytes);
        insert("$put_char", 2, StreamPutChar);
        insert("$put_chars", 2, StreamPutChars);
        // List
        insert("$skip_max_list", 4, ListSkipMax);
        insert("$list_skip_max", 4, ListSkipMax);
        // iStorage
        insert("$istorage_reserve", 1, IStorageReserve);
        insert("$istorage_release", 1, IStorageRelease);
        insert("$istorage_length", 2, IStorageLength);
        insert("$istorage_clear", 1, IStorageClear);
        insert("$istorage_insert", 3, IStorageInsert);
        insert("$istorage_remove", 3, IStorageRemove);
        insert("$istorage_list", 4, IStorageList);
        insert("$istorage_forward", 3, IStorageForward);
        // Token
        insert("$token_from_chars", 5, Token);
        // Miscellaneous
        insert("$info", 0, Info);
        insert("$args", 1, Arguments);
        insert("$canonicalize", 2, Canonicalize);
        insert("$library", 2, Library);
        insert("$inferences", 1, Inferences);
        insert("$wall_time", 1, WallTime);
        insert("$op", 3, Operator);
        insert("$prolog_flag", 3, Flag);

        map
    }
}
