#![allow(dead_code)]
/// Compiler 0.
// TODO: Write better optimizer, tools (inspect, study), data structure (graph).
pub(crate) mod clause;
pub(crate) mod query;
mod wir;

use alloc::vec::Vec;
use alloc::{format, vec};
use core::hash::Hash;
use core::{cmp, iter, mem};

use hashbrown::{HashMap, HashSet};
use pl::term::{Visitor, VisitorMut};
use prolog as pl;

use self::cell::con;
pub use self::clause::Clause;
pub use self::query::Query;
use self::wir::*;
use crate::constants::*;
use crate::insn::Insn;
use crate::insn::{self, pa, rg};
use crate::insn::{chc, ctl, cut, get, put, set, swo, uni};
use crate::types::Table;
use crate::{Arity, Machine, Pi};
use crate::{arity, cell};

// [Allocate], Head, [Neck], [Get], Body, [Deallocate], Proceed

type Id = u32;
type Vertices = HashSet<Id>;
type Graph = HashMap<Id, Vertices>;
type Code = Vec<Insn>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Storage {
    Reg,
    Heap,
    Stack,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Constraint<T> {
    Put(T),
    Get(T),
}

type Predicate = Vec<Clause>;

impl Machine {
    pub fn compile_predicates_from_clauses(&mut self, clauses: Vec<Clause>) {
        let mut predicates: Vec<(_, Vec<_>)> = Vec::new();
        for clause in clauses {
            let (name, arity) = clause.indicator();
            let name = self.mk_atom(&**name).unwrap();
            let arity = Arity::try_from(arity).unwrap();
            let pi = Pi::from((name, arity));
            match predicates.last_mut() {
                Some((pi0, clauses)) if *pi0 == pi => clauses.push(clause),
                _ => predicates.push((pi, vec![clause])),
            }
        }
        // Predicates could be compiled in parallel.
        let pi_code: Vec<_> = predicates
            .into_iter()
            .map(|(pi, predicate)| (pi, self.compile_predicate(predicate)))
            .collect();
        let mut p = self.code.len();
        if (p + pi_code.iter().map(|(_, code)| code.len()).sum::<usize>())
            >> insn::addr::BITS
            > 0
        {
            log::warn!("Predicate Address Overflow")
        }
        for (pi, code) in pi_code.into_iter() {
            use crate::debug::P;

            log::info!("{:?}", P(&*self, pi));
            code.iter().for_each(|&insn| {
                log::info!(
                    "{} {:?} {:0width$b}",
                    p,
                    P(&*self, insn),
                    insn.into_raw() >> 8,
                    width = (insn::BITS as usize - 8)
                );
                p += 1
            });
            {
                let p = self.code.len() as insn::addr::Raw;
                self.code.extend(code);
                if self.pi_pa.insert(pi, pa::compiled(pi.arity(), p)).is_some()
                {
                    if log::log_enabled!(log::Level::Warn) {
                        log::warn!("Overwriting predicate {:?}", P(&*self, pi))
                    }
                }
            }
        }
        // pi_code
        //     .into_iter()
        //     .inspect(|(pi, code)| {
        //         // log::info!("{:?}", pi);
        //         code.iter().for_each(|insn| {
        //             // log::info!("{} {:?}", p, insn);
        //             p += 1
        //         });
        //     })
        //     .for_each(|(pi, code)| {
        //         let p = self.code.len() as insn::addr::Raw;
        //         self.code.extend(code);
        //         if self
        //             .pi_pa
        //             .insert(pi, pa::compiled(pi.arity(), p))
        //             .is_some()
        //         {
        //             // log::warn!("Overwriting predicate {:?}", pi)
        //         }
        //     });
    }

    pub fn compile_query(&mut self, query: Query) -> Code {
        let (head, body) = query.into();
        self.compile(head, body)
    }

    pub fn compile_predicate(&mut self, mut predicate: Predicate) -> Code {
        let mut code = vec![Insn::from(cut::block())];
        match first_instantiated_index(&predicate) {
            None => {
                if predicate.len() == 1 {
                    let clause = predicate.pop().unwrap();
                    code.extend(self.compile_clause(clause));
                } else {
                    let last = predicate.pop().unwrap();
                    let mut iter = predicate.into_iter();
                    let first = iter.next().unwrap();
                    let _code = self.compile_clause(first);
                    let l = (_code.len() + 1).try_into().unwrap();
                    code.push(Insn::from(chc::try_me_else(l)));
                    code.extend(_code);
                    for clause in iter {
                        let _code = self.compile_clause(clause);
                        let l = (_code.len() + 1).try_into().unwrap();
                        let insn = Insn::from(chc::retry_me_else(l));
                        code.push(insn);
                        code.extend(_code);
                    }
                    code.push(Insn::from(chc::trust_me()));
                    code.extend(self.compile_clause(last));
                }
            }
            Some(index) => {
                log::trace!("predicate: {}", predicate.len());
                let mut sequence = split_clauses(index, predicate);
                if sequence.len() == 1 {
                    let subsequence = sequence.pop().unwrap();
                    code.extend(self.compile_subsequence(index, subsequence));
                } else {
                    let last = sequence.pop().unwrap();
                    let mut iter = sequence.into_iter();
                    let first = iter.next().unwrap();
                    let _code = self.compile_subsequence(index, first);
                    let l = (_code.len() + 1).try_into().unwrap();
                    code.push(Insn::from(chc::try_me_else(l)));
                    code.extend(_code);
                    for subsequence in iter {
                        let _code =
                            self.compile_subsequence(index, subsequence);
                        let l = (_code.len() + 1).try_into().unwrap();
                        let insn = Insn::from(chc::retry_me_else(l));
                        code.push(insn);
                        code.extend(_code);
                    }
                    code.push(Insn::from(chc::trust_me()));
                    code.extend(self.compile_subsequence(index, last));
                }
            }
        }

        code
    }

    pub fn compile_clause(&mut self, clause: Clause) -> Code {
        let (head, body) = clause.into();
        self.compile(head, body)
    }

    fn compile_subsequence(
        &mut self,
        index: usize,
        mut subsequence: Vec<Clause>,
    ) -> Code {
        if subsequence.len() == 1 {
            let clause = subsequence.pop().unwrap();
            self.compile_clause(clause)
        } else {
            let mut constants = HashMap::new();
            let mut structures = HashMap::new();
            let mut lists = Vec::new();
            subsequence.iter().enumerate().for_each(
                |(i, clause)| match &clause.args()[index] {
                    pl::Term::Variable(..) => unreachable!(),
                    pl::Term::Atomic(c) => {
                        constants
                            .entry(c.clone())
                            .or_insert_with(Vec::new)
                            .push(i);
                    }
                    term @ pl::Term::Compound(..) => {
                        let pi = term.indicator().unwrap();
                        if (&**pi.0, pi.1) == (".", 2) {
                            lists.push(i);
                        } else {
                            let name = self.mk_atom(&**pi.0).unwrap();
                            let arity = Arity::try_from(pi.1).unwrap();
                            let pi = Pi::from((name, arity));
                            structures
                                .entry(pi)
                                .or_insert_with(Vec::new)
                                .push(i);
                        }
                    }
                },
            );
            let mut codes = Vec::with_capacity(subsequence.len());
            {
                let last = subsequence.pop().unwrap();
                let mut iter = subsequence.into_iter();
                let first = iter.next().unwrap();
                let mut code = self.compile_clause(first);
                let l = (code.len() + 1).try_into().unwrap();
                code.insert(0, Insn::from(chc::try_me_else(l)));
                codes.push(code);
                for clause in iter {
                    let mut code = self.compile_clause(clause);
                    let l = (code.len() + 1).try_into().unwrap();
                    let insn = Insn::from(chc::retry_me_else(l));
                    code.insert(0, insn);
                    codes.push(code);
                }
                let mut code = self.compile_clause(last);
                code.insert(0, Insn::from(chc::trust_me()));
                codes.push(code);
            }

            let c_size: insn::addr::Raw = constants
                .values()
                .filter(|vec| vec.len() > 1)
                .map(|vec| vec.len() as insn::addr::Raw)
                .sum();
            let l_size = lists.len() as insn::addr::Raw;
            let s_size: insn::addr::Raw = structures
                .values()
                .filter(|vec| vec.len() > 1)
                .map(|vec| vec.len() as insn::addr::Raw)
                .sum();

            // Number of switch_on instruction.
            let mut shift2 = 0;
            // Number of choice instruction.
            let size = {
                let mut size = 0;
                if c_size > 1 {
                    shift2 += 1;
                    size += c_size;
                } else if constants.len() > 1 {
                    shift2 += 1;
                }
                if l_size > 1 {
                    size += l_size;
                }
                if s_size > 1 {
                    shift2 += 1;
                    size += s_size;
                } else if structures.len() > 1 {
                    shift2 += 1;
                }
                size
            };
            // Size of switch_on section.
            let v = 1 + shift2 + size;
            let index_code = |i| -> insn::addr::Raw {
                // +1 to skip try_me_else/retry_me_else/trust_me
                1 + codes[..i]
                    .iter()
                    .map(|code| code.len() as insn::addr::Raw)
                    .sum::<insn::addr::Raw>()
            };

            // eprintln!("cls: {:?} {:?} {:?}", constants, lists, structures);
            // eprintln!("{} {} {}  {} {}", c_size, l_size, s_size, shift2, size);

            let mut code = Code::new();
            let n = index.try_into().unwrap();
            code.push(Insn::from(swo::term(n, 0, 0, 0, 0)));

            // The order is constant, list, structure.
            let mut _shift2 = 0;
            let mut _size = 0;

            // Constant.
            let c = if c_size > 1 || constants.len() > 1 {
                _shift2 += 1;
                let c = code.len() as insn::addr::Raw;
                let _shift = shift2 - _shift2 + _size;
                let (_code, table) =
                    shifts_code_table(v - c, _shift, &codes[..], constants);
                let table: Table<_, _> = table
                    .into_iter()
                    // .map(|(k, v)| (machine::Constant::from(k), v))
                    .map(|(k, v)| {
                        let k = match k {
                            prolog::Constant::Flt(flt) => {
                                con::from_flt(self.mk_flt(&flt).unwrap())
                            }
                            prolog::Constant::Int(int) => {
                                con::from_int(self.mk_int(&int).unwrap())
                            }
                            prolog::Constant::Atom(name) => {
                                con::from_atom(self.mk_atom(&*name).unwrap())
                            }
                        };
                        (k, v)
                    })
                    .collect();
                let table = self.strgs.cons.mk(&table) as insn::Raw;
                _size += c_size;
                code.push(Insn::from(swo::cons(n, table)));
                (c, _code)
            } else if constants.len() == 1 {
                let i = constants.into_values().next().unwrap().pop().unwrap();
                (v + index_code(i), Code::new())
            } else {
                (0, Code::new())
            };

            // List.
            let l = if l_size > 1 {
                let l = code.len() as insn::addr::Raw + _size;
                let _code = choice_code(&codes[..], lists);
                _size += l_size;
                (l, _code)
            } else if l_size == 1 {
                let i = lists.pop().unwrap();
                (v + index_code(i), Code::new())
            } else {
                (0, Code::new())
            };

            // Structure.
            let s = if s_size > 1 || structures.len() > 1 {
                _shift2 += 1;
                let s = code.len() as insn::addr::Raw;
                let _shift = shift2 - _shift2 + _size;
                let (_code, table) =
                    shifts_code_table(v - s, _shift, &codes[..], structures);
                let table: Table<_, _> = table
                    .into_iter()
                    // .map(|(pi, idx)| {
                    //     // let name = self.mk_atom(&**pi.0).unwrap();
                    //     // let arity = Arity::try_from(pi.1).unwrap();
                    //     // let pi = Pi::from((name, arity));
                    //     (pi, idx)
                    // })
                    .collect();
                let table = self.strgs.strs.mk(&table) as insn::Raw;
                _size += s_size;
                code.push(Insn::from(swo::strs(n, table)));
                (s, _code)
            } else if structures.len() == 1 {
                let i = structures.into_values().next().unwrap().pop().unwrap();
                (v + index_code(i), Code::new())
            } else {
                (0, Code::new())
            };

            debug_assert!(_size == size);
            debug_assert!(_shift2 == shift2);

            let [c, l, s] = [c, l, s].map(|(l, _code)| {
                code.extend(_code);
                l
            });
            if v >> swo::SIZE > 0
                || c >> swo::SIZE > 0
                || l >> swo::SIZE > 0
                || s >> swo::SIZE > 0
            {
                // log::warn!("Indexing");
                code.clear();
                code.extend(
                    codes.into_iter().flat_map(|code| code.into_iter()),
                );
                return code;
            }
            code[0] = Insn::from(swo::term(n, v, c, l, s));

            for (i, insn0) in code.iter_mut().rev().enumerate() {
                match (insn0.tag(), insn0.value()) {
                    (insn::Chc, insn) => {
                        let insn = unsafe { chc::from_raw(insn) };
                        match insn.tag() {
                            chc::Try => {
                                let l = insn.value() as insn::addr::Raw
                                    + i as insn::addr::Raw;
                                *insn0 = Insn::from(chc::r#try(l))
                            }
                            chc::Retry => {
                                let l = insn.value() as insn::addr::Raw
                                    + i as insn::addr::Raw;
                                *insn0 = Insn::from(chc::retry(l))
                            }
                            chc::Trust => {
                                let l = insn.value() as insn::addr::Raw
                                    + i as insn::addr::Raw;
                                *insn0 = Insn::from(chc::trust(l))
                            }
                            // tag @ (chc::Try | chc::Retry | chc::Trust) => {
                            //     let value = insn.value() as insn::addr::Raw
                            //         + i as insn::addr::Raw;
                            //     let insn = unsafe {
                            //         let value = tag as insn::Raw
                            //             | (value as insn::Raw)
                            //                 << chc::tag::BITS;
                            //         chc::from_raw(value)
                            //     };
                            //     *insn0 = Insn::from(insn);
                            // }
                            _ => (),
                        }
                    }
                    // Insn::Chc(insn) => match insn {
                    //     chc::r#try(ref mut l)
                    //     | chc::retry(ref mut l)
                    //     | chc::trust(ref mut l) => *l += i,
                    //     _ => (),
                    // },
                    _ => (),
                }
            }
            code.extend(codes.into_iter().flat_map(|code| code.into_iter()));
            code
        }
    }

    fn compile(
        &mut self,
        head: Option<pl::Term>,
        mut body: Vec<pl::Term>,
    ) -> Code {
        assert!(head.is_some() || !body.is_empty());
        let is_false = |term: &pl::Term| match term {
            pl::Term::Atomic(pl::Constant::Atom(name)) => &**name == "false",
            _ => false,
        };
        let is_true = |term: &pl::Term| match term {
            pl::Term::Atomic(pl::Constant::Atom(name)) => &**name == "true",
            _ => false,
        };
        let is_cut = |term: &pl::Term| match term {
            pl::Term::Variable(name) => &**name == "!",
            _ => false,
        };
        let (head, mut body) = {
            let mut rename = Rename::new();
            match head {
                Some(ref head) => Visitor::visit_term(&mut rename, head),
                None => (),
            }
            body.iter().for_each(|goal| Visitor::visit_term(&mut rename, goal));
            // Optimization.
            {
                match body.iter().position(is_false) {
                    Some(i) => body.truncate(i + 1),
                    None => (),
                }
                body.retain(|goal| !is_true(goal));
            }
            let head = match head {
                Some(mut head) => {
                    VisitorMut::visit_term(&mut rename, &mut head);
                    Some(head)
                }
                None => None,
            };
            let mut body: Vec<_> = body
                .into_iter()
                .map(|mut goal| {
                    VisitorMut::visit_term(&mut rename, &mut goal);
                    goal
                })
                .map(|goal| match goal {
                    pl::Term::Atomic(prolog::Constant::Atom(name))
                        if &*name == "!" =>
                    {
                        pl::Term::Variable(prolog::Var::from(&*name))
                    }
                    term => term,
                })
                .collect();
            body.dedup_by(|t0, t1| is_cut(t0) && is_cut(t1)); // Optimization.
            if head.is_none() && body.is_empty() {
                let name = pl::Atom::from("true");
                body.push(pl::Term::Atomic(prolog::Constant::Atom(name)))
            }
            (head, body)
        };

        // Cut.
        let (body, neck_get) = match body.first() {
            Some(term) if is_cut(term) => {
                body.remove(0);
                let neck = true;
                let get = body.iter().any(is_cut);
                (body, (neck, get))
            }
            _ => {
                let neck = false;
                let get = body.iter().any(is_cut);
                (body, (neck, get))
            }
        };

        let ss = single_variables(&head, &body);
        let (ys0, yss) = permanent_terms(&head, &body);
        let allocation = body.len() > 1;
        let (hcode, codes) = self.generate(&head, &body, &yss, &ys0, &ss);
        let mut code = Code::new();

        // Allocate.
        if allocation {
            log::trace!("{:?} ys0: {:?}", head, ys0);
            code.push(Insn::from(ctl::allocate(ys0.len() as _)));
        }
        // Head.
        code.extend(hcode);
        // Neck.
        if neck_get.0 {
            code.push(Insn::from(cut::neck()));
        }
        // Get.
        if neck_get.1 {
            let n = ys0.iter().position(|&y| is_cut(y)).unwrap();
            code.push(Insn::from(cut::get(rg::y(n))));
        }
        // Body.
        code.extend(codes.into_iter().flat_map(|code| code.into_iter()));
        // Last call optimization.
        {
            match code.last().copied() {
                Some(insn) => match (insn.tag(), insn.value()) {
                    (insn::Ctl, insn) => {
                        let insn = unsafe { ctl::from_raw(insn) };
                        match insn.tag() {
                            ctl::Call => {
                                use self::con::pi;
                                use crate::debug::P;

                                let data = insn.value();
                                let pa = unsafe {
                                    let value = data & ((1 << pa::BITS) - 1);
                                    pa::from_raw(value as insn::Raw)
                                };
                                code.pop();
                                let pi =
                                    unsafe { pi::from_raw(pa.value() as _) };
                                let (name, arity) = (pi.name(), *pi.arity());
                                let insn = match (&*P(&*self, &name), arity) {
                                    ("false", 0) => ctl::r#return(),
                                    _ => ctl::execute(pa),
                                };
                                code.push(Insn::from(insn))
                            }
                            _ => code.push(Insn::from(ctl::proceed())),
                        }
                    }
                    _ => code.push(Insn::from(ctl::proceed())),
                },
                None => code.push(Insn::from(ctl::proceed())),
            }
        }
        // Deallocate.
        if allocation {
            let insn = code.pop().unwrap();
            code.push(Insn::from(ctl::deallocate()));
            code.push(insn);
        }
        {
            iter::empty().chain(head).chain(body).for_each(pl::Term::drop)
        }

        code
    }

    fn generate(
        &mut self,
        head: &Option<pl::Term>,
        body: &[pl::Term],
        yss: &[Vec<&pl::Term>],
        ys0: &[&pl::Term],
        ss: &[&pl::Term],
    ) -> (Vec<Insn>, Vec<Vec<Insn>>) {
        // if head.is_none() && body.is_empty() {
        //     return (Vec::new(), Vec::new());
        // }
        assert!(head.is_some() || !body.is_empty());
        let is_cut = |term: &pl::Term| match term {
            pl::Term::Variable(name) => &**name == "!",
            _ => false,
        };
        let n = ys0.len();
        // let mut registers: Vec<_> = (0..n).map(|i| Some(rg::y(i))).collect();
        let mut registers: Vec<_> =
            (0..n).map(Rg::Y).map(Option::Some).collect();
        let mut tis = HashMap::new();
        let mut locality = HashMap::new();
        let (mut hwcode, hxs) = match head {
            Some(head) => {
                // let (mut wcode, xs) =
                //     head_insn2(&ys0, &mut registers, &mut tis, head);
                let (mut wcode, xs) =
                    head_insn(ys0, &mut registers, &mut tis, head);
                void_optimization(n, &tis, ss, &mut wcode);
                local_pass(n, &tis, &[], &mut locality, &mut wcode);
                (wcode, xs)
            }
            None => (Vec::new(), Vec::new()),
        };
        let mut n0 = ys0.len();
        let mut wcodexs: Vec<_> = body
            .iter()
            .enumerate()
            .map(|(i, goal)| match goal {
                term if is_cut(term) => {
                    n0 -= yss[i].len();
                    let n = ys0.iter().position(|&t| t == term).unwrap();
                    (vec![Wir::Cut(Cut::Down(Rg::Y(n)))], Vec::new())
                }
                goal => {
                    n0 -= yss[i].len();
                    let pi = goal.indicator().unwrap();
                    let ys = &yss[i];
                    // let (mut wcode, xs) =
                    //     goal_insn2(&ys0, &mut registers, &mut tis, goal);
                    let (mut wcode, xs) =
                        goal_insn(ys0, &mut registers, &mut tis, goal);
                    void_optimization(n, &tis, ss, &mut wcode);
                    local_pass(n, &tis, ys, &mut locality, &mut wcode);
                    wcode.push(Wir::Ctl(Ctl::Call(pi, n0)));
                    {
                        let n = Id::try_from(n).unwrap();
                        tis.retain(|_, &mut v| v < n);
                        locality.retain(|&k, _| k < n);
                    }
                    // (mem::replace(&mut head, None), Some(goal))
                    (wcode, xs)
                }
            })
            .collect();
        // TODO: Do "void optimization" here.
        /*
        let n = cmp::max(head.iter().count(), body.iter().count());
        iter::empty()
            .chain(iter::once(Some((hwcode, hxs))))
            .chain(iter::repeat(None))
            .zip(
                iter::empty()
                    .chain(wcodexs.into_iter().map(Some))
                    .chain(iter::repeat(None)),
            )
            .take(n);
        */
        // TODO: Find an alternative to this:
        let (hcode, codes) = match wcodexs.first_mut() {
            None => {
                let harity = hxs.len();
                // Constraints.
                let hcs = constraints(&registers, n, &hxs, &[], &hwcode);
                // Colors.
                let colorss = colorings(&registers, harity, &hcs);
                let r = |(v, y): (_, &Option<_>)| {
                    (Id::try_from(v).unwrap(), y.unwrap())
                };
                let colorss: Vec<HashMap<_, _>> = colorss
                    .into_iter()
                    .map(|colors| {
                        colors
                            .into_iter()
                            .map(|(v, i)| (v, Rg::X(i)))
                            .chain(registers.iter().enumerate().take(n).map(r))
                            .collect()
                    })
                    .collect();
                // Best colors.
                let colors = colorss
                    .iter()
                    .map(|colors| {
                        let mut hwcode = hwcode.clone();
                        nop_optimization(&registers, colors, &mut hwcode);
                        (colors, hwcode.len())
                    })
                    .min_by_key(|&(_, len)| len)
                    .unwrap()
                    .0;
                // Code Generation.
                nop_optimization(&registers, colors, &mut hwcode);
                let hcode = hwcode
                    .into_iter()
                    .map(|insn| self.label(colors, insn))
                    .collect();
                (hcode, Vec::new())
            }
            Some((wcode, xs)) => {
                let arity = xs.len();
                let hold: Vec<_> = hwcode
                    .iter()
                    .cloned()
                    .chain(wcode.iter().cloned())
                    .collect();
                // Constraints.
                let cs = constraints(&registers, n, &hxs, xs, &hold);
                // Colors.
                let colorss = colorings(&registers, arity, &cs);
                let r = |(v, y): (_, &Option<_>)| {
                    (Id::try_from(v).unwrap(), y.unwrap())
                };
                let colorss: Vec<HashMap<_, _>> = colorss
                    .into_iter()
                    .map(|colors| {
                        colors
                            .into_iter()
                            .map(|(v, i)| (v, Rg::X(i)))
                            .chain(registers.iter().enumerate().take(n).map(r))
                            .collect()
                    })
                    .collect();
                // Best colors.
                let colors = colorss
                    .iter()
                    .map(|colors| {
                        let mut hold = hold.clone();
                        nop_optimization(&registers, colors, &mut hold);
                        (colors, hold.len())
                    })
                    .min_by_key(|&(_, len)| len)
                    .unwrap()
                    .0;
                // Code Generation.
                nop_optimization(&registers, colors, &mut hwcode);
                let hcode = hwcode
                    .iter()
                    .cloned()
                    .map(|insn| self.label(colors, insn))
                    .collect();
                let mut hold = hwcode.clone();
                hold.extend(wcode.iter().cloned());
                nop_optimization(&registers, colors, &mut hold);
                let hold: Vec<_> =
                    hold.into_iter().skip(hwcode.len()).collect();
                let code = hold
                    .iter()
                    .cloned()
                    .map(|insn| self.label(colors, insn))
                    .collect();
                let mut codes = vec![code];
                codes.extend(wcodexs.into_iter().skip(1).map(
                    |(mut wcode, xs)| {
                        let arity = xs.len();
                        // Constraints.
                        let cs = constraints(&registers, n, &[], &xs, &wcode);
                        // Colors.
                        let colorss = colorings(&registers, arity, &cs);
                        let colorss: Vec<HashMap<_, _>> = colorss
                            .into_iter()
                            .map(|colors| {
                                colors
                                    .into_iter()
                                    .map(|(v, i)| (v, Rg::X(i)))
                                    .chain(
                                        registers
                                            .iter()
                                            .enumerate()
                                            .take(n)
                                            .map(r),
                                    )
                                    .collect()
                            })
                            .collect();
                        // Best colors.
                        let colors = colorss
                            .iter()
                            .map(|colors| {
                                let mut wcode = wcode.clone();
                                nop_optimization(
                                    &registers, colors, &mut wcode,
                                );
                                (colors, wcode.len())
                            })
                            .min_by_key(|&(_, len)| len)
                            .unwrap()
                            .0;
                        // Code Generation.
                        nop_optimization(&registers, colors, &mut wcode);
                        wcode
                            .into_iter()
                            .map(|insn| self.label(colors, insn))
                            .collect()
                    },
                ));
                (hcode, codes)
            }
        };
        (hcode, codes)
    }

    fn label<'term>(
        &mut self,
        colors: &HashMap<Id, Rg>,
        insn: Wir<'term>,
    ) -> Insn {
        match insn {
            Wir::Put(Ha::Variable(v), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(put::variable(v, i))
            }
            Wir::Put(Ha::Value(v), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(put::value(v, i))
            }
            Wir::Put(Ha::Unsafe(y), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let n = match colors[&y] {
                    Rg::Y(n) => n,
                    _ => unreachable!(),
                };
                let n = rg::y(n);
                Insn::from(put::unsafe_value(n, i))
            }
            Wir::Put(Ha::Structure((name, arity)), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let name = self.mk_atom(name).unwrap();
                let arity = Arity::try_from(arity).unwrap();
                let pi = Pi::from((name, arity));
                Insn::from(put::structure(pi, i))
            }
            Wir::Put(Ha::List, a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                Insn::from(put::list(i))
            }
            Wir::Put(Ha::Constant(c), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let c = match c {
                    prolog::Constant::Flt(flt) => {
                        con::from_flt(self.mk_flt(flt).unwrap())
                    }
                    prolog::Constant::Int(int) => {
                        con::from_int(self.mk_int(int).unwrap())
                    }
                    prolog::Constant::Atom(name) => {
                        con::from_atom(self.mk_atom(name).unwrap())
                    }
                };
                Insn::from(put::constant(c, i))
            }
            Wir::Get(Ha::Variable(v), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(get::variable(v, i))
            }
            Wir::Get(Ha::Value(v), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(get::value(v, i))
            }
            insn @ Wir::Get(Ha::Unsafe(_), _) => {
                panic!("Unexpected instruction: {:?}", insn)
            }
            Wir::Get(Ha::Structure((name, arity)), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let name = self.mk_atom(name).unwrap();
                let arity = Arity::try_from(arity).unwrap();
                let pi = Pi::from((name, arity));
                Insn::from(get::structure(pi, i))
            }
            Wir::Get(Ha::List, a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                Insn::from(get::list(i))
            }
            Wir::Get(Ha::Constant(c), a) => {
                let i = match colors[&a] {
                    Rg::X(i) => i,
                    _ => unreachable!(),
                };
                let i = i.try_into().unwrap();
                let c = match c {
                    prolog::Constant::Flt(flt) => {
                        con::from_flt(self.mk_flt(flt).unwrap())
                    }
                    prolog::Constant::Int(int) => {
                        con::from_int(self.mk_int(int).unwrap())
                    }
                    prolog::Constant::Atom(name) => {
                        con::from_atom(self.mk_atom(name).unwrap())
                    }
                };
                Insn::from(get::constant(c, i))
            }
            Wir::Set(Ar::Variable(v)) => {
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(set::variable(v))
            }
            Wir::Set(Ar::Value(v)) => {
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(set::value(v))
            }
            Wir::Set(Ar::Local(v)) => {
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(set::local_value(v))
            }
            Wir::Set(Ar::Constant(c)) => {
                let c = match c {
                    prolog::Constant::Flt(flt) => {
                        con::from_flt(self.mk_flt(flt).unwrap())
                    }
                    prolog::Constant::Int(int) => {
                        con::from_int(self.mk_int(int).unwrap())
                    }
                    prolog::Constant::Atom(name) => {
                        con::from_atom(self.mk_atom(name).unwrap())
                    }
                };
                Insn::from(set::constant(c))
            }
            Wir::Set(Ar::Void(n)) => {
                let n = n.try_into().unwrap();
                Insn::from(set::void(n))
            }
            Wir::Uni(Ar::Variable(v)) => {
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(uni::variable(v))
            }
            Wir::Uni(Ar::Value(v)) => {
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(uni::value(v))
            }
            Wir::Uni(Ar::Local(v)) => {
                let v = match colors[&v] {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(uni::local_value(v))
            }
            Wir::Uni(Ar::Constant(c)) => {
                let c = match c {
                    prolog::Constant::Flt(flt) => {
                        con::from_flt(self.mk_flt(flt).unwrap())
                    }
                    prolog::Constant::Int(int) => {
                        con::from_int(self.mk_int(int).unwrap())
                    }
                    prolog::Constant::Atom(name) => {
                        con::from_atom(self.mk_atom(name).unwrap())
                    }
                };
                Insn::from(uni::constant(c))
            }
            Wir::Uni(Ar::Void(n)) => {
                let n = n.try_into().unwrap();
                Insn::from(uni::void(n))
            }
            // Wir::Ctl(insn) => Insn::from(insn),
            Wir::Ctl(Ctl::Allocate(nop)) => {
                let nop = nop.try_into().unwrap();
                Insn::from(ctl::allocate(nop))
            }
            Wir::Ctl(Ctl::Deallocate) => Insn::from(ctl::deallocate()),
            Wir::Ctl(Ctl::Call((name, arity), nop)) => {
                let nop = nop.try_into().unwrap();
                let name = self.mk_atom(name).unwrap();
                let arity = Arity::try_from(arity).unwrap();
                let pi = Pi::from((name, arity));
                let pa = pa::runtime(pi);
                Insn::from(ctl::call(pa, nop))
            }
            Wir::Ctl(Ctl::Execute((name, arity))) => {
                let name = self.mk_atom(name).unwrap();
                let arity = Arity::try_from(arity).unwrap();
                let pi = Pi::from((name, arity));
                let pa = pa::runtime(pi);
                Insn::from(ctl::execute(pa))
            }
            Wir::Ctl(Ctl::Proceed) => Insn::from(ctl::proceed()),
            // Wir::Cut(insn) => Insn::from(insn),
            Wir::Cut(Cut::Block) => Insn::from(cut::block()),
            Wir::Cut(Cut::Neck) => Insn::from(cut::neck()),
            Wir::Cut(Cut::Get(v)) => {
                let v = match v {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(cut::get(v))
            }
            Wir::Cut(Cut::Set(v)) => {
                let v = match v {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(cut::set(v))
            }
            Wir::Cut(Cut::Down(v)) => {
                let v = match v {
                    Rg::X(n) => rg::x(n),
                    Rg::Y(n) => rg::y(n),
                };
                Insn::from(cut::down(v))
            }
        }
    }
}

struct Rename {
    names: HashSet<pl::Var>,
    id: usize,
}

impl Rename {
    fn new() -> Self {
        let names = HashSet::new();
        let id = 0;
        Self { names, id }
    }
}

impl<'term> prolog::term::Visitor<'term> for Rename {
    fn visit_variable(&mut self, name: &'term pl::Var) {
        self.names.insert(pl::Var::clone(name));
    }
}

impl prolog::term::VisitorMut for Rename {
    fn visit_variable(&mut self, name: &mut pl::Var) {
        if &**name == "_" {
            loop {
                let new = pl::Var::from(format!("_{}", self.id));
                self.id += 1;
                if !self.names.contains(&new) {
                    *name = new;
                    break;
                }
            }
        }
    }
}

/// First instantiated index consecutively over clauses.
fn first_instantiated_index(predicate: &Predicate) -> Option<usize> {
    let mut index = None;
    match predicate.first() {
        None => return index,
        // Some(_) if predicate.len() >> (swo::SIZE - 2) > 0 => return index,
        Some(clause) if clause.args().is_empty() => return index,
        Some(_) => (),
    }
    let mut map = Table::new();
    for clause in predicate.iter() {
        for (i, term) in
            clause.args().iter().take(arity::MAX as usize).enumerate()
        {
            match index {
                Some(index) if i >= index => break,
                Some(_) | None => (),
            }
            let j = map.entry(i).or_insert(0);
            match *term {
                pl::Term::Variable(..) => *j = 0,
                _ => {
                    *j += 1;
                    if *j < 2 {
                        continue;
                    }
                    map.retain(|&k, _| k < i);
                    index = Some(i);
                    break;
                }
            }
        }
    }
    index
}

fn split_clauses(index: usize, predicate: Predicate) -> Vec<Vec<Clause>> {
    let mut sequence = Vec::new();
    let mut variable = true;
    for clause in predicate {
        match clause.args()[index] {
            pl::Term::Variable(..) => {
                sequence.push(vec![clause]);
                variable = true
            }
            _ => {
                if variable {
                    sequence.push(vec![clause]);
                    variable = false
                } else {
                    sequence.last_mut().unwrap().push(clause)
                }
            }
        }
    }
    sequence
}

fn choice_code(codes: &[Code], mut labels: Vec<usize>) -> Code {
    let index_code = |i| -> insn::addr::Raw {
        // +1 to skip try_me_else/retry_me_else/trust_me
        1 + codes[..i]
            .iter()
            .map(|code| code.len() as insn::addr::Raw)
            .sum::<insn::addr::Raw>()
    };
    let mut code = Code::with_capacity(labels.len());
    let last = labels.pop().unwrap();
    let mut iter = labels.into_iter();

    let first = iter.next().unwrap();
    let l = index_code(first);
    code.push(Insn::from(chc::r#try(l + 1)));
    for l in iter.map(index_code) {
        code.push(Insn::from(chc::retry(l + 1)));
    }
    let l = index_code(last);
    code.push(Insn::from(chc::trust(l + 1)));

    code
}

fn shifts_code_table<T: Eq + Hash + Ord>(
    shift: insn::addr::Raw,
    tshift: insn::addr::Raw,
    codes: &[Code],
    table: HashMap<T, Vec<usize>>,
) -> (Code, Table<T, insn::addr::Raw>) {
    let index_code = |i| -> insn::addr::Raw {
        // +1 to skip try_me_else/retry_me_else/trust_me
        1 + codes[..i]
            .iter()
            .map(|code| code.len() as insn::addr::Raw)
            .sum::<insn::addr::Raw>()
    };
    let mut code = Code::new();
    let mut acc = tshift + 1; // +1 for switch_on_constant/switch_on_structure
    let mut table: Vec<_> = table.into_iter().collect();
    table.sort();
    let table: Table<_, _> = table
        .into_iter()
        .map(|(key, mut labels)| {
            let len = labels.len() as insn::addr::Raw;
            if len > 1 {
                code.extend(choice_code(codes, labels));

                let i = acc;
                acc += len;
                (key, i)
            } else {
                let i = labels.pop().unwrap();
                let l = index_code(i) + shift;
                (key, l)
            }
        })
        .collect();

    (code, table)
}

// TODO: This analysis can and should be done with Wir.
fn single_variables<'term>(
    head: &'term Option<pl::Term>,
    body: &'term [pl::Term],
) -> Vec<&'term pl::Term> {
    let is_cut = |term: &pl::Term| match term {
        pl::Term::Variable(name) => &**name == "!",
        _ => false,
    };
    // Only variables in unvisited structure are collected if false.
    let revisit = false;
    let mut vcs = HashMap::new();
    let mut visited = HashSet::new();
    let mut pdl: Vec<_> = head
        .iter()
        .chain(body.iter())
        .filter_map(|term| term.args())
        .flat_map(|args| args.iter().rev())
        .rev()
        .collect();
    while let Some(term) = pdl.pop() {
        match term {
            term @ pl::Term::Variable(..) => *vcs.entry(term).or_insert(0) += 1,
            pl::Term::Atomic(..) => (),
            term @ pl::Term::Compound(.., args) => {
                if revisit || visited.insert(term) {
                    pdl.extend(args.iter().rev())
                }
            }
        }
    }
    let ss: Vec<_> = vcs
        .iter()
        .filter(|&(_, &v)| v <= 1)
        .filter(|&(&k, _)| !is_cut(k))
        .map(|(&k, _)| k)
        .collect();

    ss
}

// TODO: This analysis could and should be done with Wir.
fn permanent_terms<'term>(
    head: &'term Option<pl::Term>,
    body: &'term [pl::Term],
) -> (Vec<&'term pl::Term>, Vec<Vec<&'term pl::Term>>) {
    let is_cut = |term: &pl::Term| match term {
        pl::Term::Variable(name) => &**name == "!",
        _ => false,
    };
    let cut = body.iter().find(|&term| is_cut(term));
    // Only variables are collected if true.
    let revisit = false;
    let mut tss = Vec::new();
    let mut visited = HashSet::new();
    let mut pdl: Vec<_> = iter::empty().chain(cut).chain(head.iter()).collect();
    for term in body.iter() {
        match term {
            term @ pl::Term::Variable(..) => pdl.push(term),
            pl::Term::Atomic(..) => (),
            pl::Term::Compound(.., args) => pdl.extend(args.iter()),
        }
        pdl.reverse();
        let mut ts = Vec::new();
        while let Some(term) = pdl.pop() {
            match term {
                term @ pl::Term::Variable(..) => ts.push(term),
                pl::Term::Atomic(..) => (),
                term @ pl::Term::Compound(.., args) => {
                    if !revisit {
                        ts.push(term);
                    }
                    if revisit || visited.insert(term) {
                        pdl.extend(args.iter().rev())
                    }
                }
            }
        }
        tss.push(ts);
    }
    let mut us0 = Vec::new();
    let mut uss: Vec<Vec<_>> = tss
        .iter()
        .enumerate()
        .rev()
        .map(|(i, ts)| {
            ts.iter()
                .rev()
                .filter(|&t| {
                    !us0.contains(t)
                        && tss[..i].iter().rev().any(|ts| {
                            if ts.contains(t) {
                                us0.push(*t);
                                true
                            } else {
                                false
                            }
                        })
                })
                .cloned()
                .collect()
        })
        .collect();
    uss.reverse();

    (us0, uss)
}

fn goal_insn2<'term>(
    ys0: &[&pl::Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term pl::Term, Id>,
    term: &'term pl::Term,
) -> (Vec<Wir<'term>>, Vec<Id>) {
    fn put_arg<'term>(
        ys0: &[&pl::Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term pl::Term, Id>,
        (term, a): (&'term pl::Term, Id),
        wcode: &mut Vec<Wir<'term>>,
    ) {
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Put(Ha::Variable(v), a))
            }
            term @ pl::Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                wcode.push(Wir::Put(Ha::Variable(v), a));
                tis.insert(term, v);
            }
            pl::Term::Atomic(c) => wcode.push(Wir::Put(Ha::Constant(c), a)),
            term @ pl::Term::Compound(.., args) => {
                let pi = term.indicator().unwrap();
                let insn = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Put(Ha::List, a)
                } else {
                    Wir::Put(Ha::Structure(pi), a)
                };
                wcode.push(insn);
                wcode.extend(
                    args.iter().map(|term| set_insn(ys0, registers, tis, term)),
                );
                tis.insert(term, a); // no hash-consing.

                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        wcode.push(Wir::Get(Ha::Variable(y), a));
                        tis.insert(term, y);
                    }
                }
                // */
            }
        }
    }
    fn put_str<'term>(
        ys0: &[&pl::Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term pl::Term, Id>,
        term: &'term pl::Term,
        wcode: &mut Vec<Wir<'term>>,
    ) {
        match term {
            term if tis.contains_key(&term) => (),
            pl::Term::Variable(..) | pl::Term::Atomic(..) => (),
            term @ pl::Term::Compound(.., args) => {
                let x = Id::try_from(registers.len()).unwrap();
                registers.push(None);
                let pi = term.indicator().unwrap();
                let insn = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Put(Ha::List, x)
                } else {
                    Wir::Put(Ha::Structure(pi), x)
                };
                wcode.push(insn);
                wcode.extend(
                    args.iter().map(|term| set_insn(ys0, registers, tis, term)),
                );
                tis.insert(term, x); // no hash-consing.

                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        wcode.push(Wir::Get(Ha::Variable(y), x));
                        tis.insert(term, y);
                    }
                }
                // */
            }
        }
    }
    let arity = term.arity().unwrap();
    // Collect.
    let mut terms: Vec<_> = term.args().unwrap().iter().collect();
    {
        let keep = |term: &pl::Term| -> bool {
            match term.indicator() {
                Some((_, arity)) => arity > 0,
                None => false,
            }
        };
        let mut i = 0;
        while i < terms.len() {
            match terms[i].args() {
                Some(args) => {
                    terms.extend(args.iter().filter(|&term| keep(term)))
                }
                None => (),
            }
            i += 1;
        }
    }
    // Instructions.
    let mut wcode = Vec::new();
    let mut xs = Vec::with_capacity(arity);
    for (i, term) in terms.into_iter().enumerate().rev() {
        if i < arity {
            let a = Id::try_from(registers.len()).unwrap();
            registers.push(Some(Rg::X(i)));
            xs.push(a);
            put_arg(ys0, registers, tis, (term, a), &mut wcode);
        } else {
            put_str(ys0, registers, tis, term, &mut wcode);
        }
    }

    (wcode, xs)
}

fn head_insn2<'term>(
    ys0: &[&pl::Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term pl::Term, Id>,
    term: &'term pl::Term,
) -> (Vec<Wir<'term>>, Vec<Id>) {
    fn get_arg<'term>(
        ys0: &[&pl::Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term pl::Term, Id>,
        visited: &mut HashSet<&'term pl::Term>,
        (term, a): (&'term pl::Term, Id),
        wcode: &mut Vec<Wir<'term>>,
    ) {
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            term @ pl::Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            pl::Term::Atomic(c) => wcode.push(Wir::Get(Ha::Constant(c), a)),
            term @ pl::Term::Compound(.., args) => {
                visited.insert(term);
                //* hash-consing.
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a));
                // */
                // tis.insert(term, a); // no hash-consing.
                let pi = term.indicator().unwrap();
                let insn = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Get(Ha::List, a)
                } else {
                    Wir::Get(Ha::Structure(pi), a)
                };
                wcode.push(insn);
                wcode.extend(
                    args.iter()
                        .map(|term| unify_insn(ys0, registers, tis, term)),
                );
            }
        }
    }
    fn get_str<'term>(
        ys0: &[&pl::Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term pl::Term, Id>,
        visited: &mut HashSet<&'term pl::Term>,
        term: &'term pl::Term,
        wcode: &mut Vec<Wir<'term>>,
    ) {
        match term {
            pl::Term::Variable(..) | pl::Term::Atomic(..) => (),
            term @ pl::Term::Compound(..) if !visited.insert(term) => (),
            term @ pl::Term::Compound(.., args) => {
                let x = *tis.get(&term).unwrap();
                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        tis.insert(term, y);
                        wcode.push(Wir::Get(Ha::Variable(y), x))
                    }
                }
                // */
                let pi = term.indicator().unwrap();
                let insn = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Get(Ha::List, x)
                } else {
                    Wir::Get(Ha::Structure(pi), x)
                };
                wcode.push(insn);
                wcode.extend(
                    args.iter()
                        .map(|term| unify_insn(ys0, registers, tis, term)),
                );
            }
        }
    }
    // Collect.
    let mut terms: Vec<_> = term.args().unwrap().iter().collect();
    {
        let keep = |term: &pl::Term| -> bool {
            match term.indicator() {
                Some((_, arity)) => arity > 0,
                None => false,
            }
        };
        let mut i = 0;
        while i < terms.len() {
            match terms[i].args() {
                Some(args) => {
                    terms.extend(args.iter().filter(|&term| keep(term)))
                }
                None => (),
            }
            i += 1;
        }
    }
    // Instructions.
    let mut wcode = Vec::new();
    let arity = term.arity().unwrap();
    let mut xs = Vec::with_capacity(arity);
    let mut visited = HashSet::new();
    for (i, term) in terms.into_iter().enumerate() {
        if i < arity {
            let a = Id::try_from(registers.len()).unwrap();
            registers.push(Some(Rg::X(i)));
            xs.push(a);
            get_arg(ys0, registers, tis, &mut visited, (term, a), &mut wcode);
        } else {
            get_str(ys0, registers, tis, &mut visited, term, &mut wcode);
        }
    }

    (wcode, xs)
}

fn goal_insn<'term>(
    ys0: &[&pl::Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term pl::Term, Id>,
    term: &'term pl::Term,
) -> (Vec<Wir<'term>>, Vec<Id>) {
    let arity = term.arity().unwrap();
    let mut wcode = Vec::new();
    let mut xs = Vec::with_capacity(arity);
    let mut terms = Vec::new();
    for (i, term) in term.args().unwrap().iter().enumerate() {
        let a = Id::try_from(registers.len()).unwrap();
        registers.push(Some(Rg::X(i)));
        xs.push(a);
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Put(Ha::Variable(v), a))
            }
            term @ pl::Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                wcode.push(Wir::Put(Ha::Variable(v), a));
                tis.insert(term, v);
            }
            pl::Term::Atomic(c) => wcode.push(Wir::Put(Ha::Constant(c), a)),
            term @ pl::Term::Compound(.., args) => {
                {
                    let mut pdl: Vec<_> = args.iter().collect();
                    while let Some(term) = pdl.pop() {
                        match term {
                            pl::Term::Variable(..) | pl::Term::Atomic(..) => (),
                            term @ pl::Term::Compound(.., args) => {
                                if tis.contains_key(&term) {
                                    continue;
                                }
                                pdl.extend(args.iter());
                                terms.push(term)
                            }
                        }
                    }
                    for term in terms.drain(..).rev() {
                        if !match term {
                            pl::Term::Variable(..) | pl::Term::Atomic(..) => {
                                false
                            }
                            term @ pl::Term::Compound(..) => {
                                !tis.contains_key(&term)
                            }
                        } {
                            continue;
                        }
                        let x = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        let pi = term.indicator().unwrap();
                        let insn = if (&**pi.0, pi.1) == (".", 2) {
                            Wir::Put(Ha::List, x)
                        } else {
                            Wir::Put(Ha::Structure(pi), x)
                        };
                        wcode.push(insn);
                        wcode.extend(
                            term.args().unwrap().iter().map(|term| {
                                set_insn(ys0, registers, tis, term)
                            }),
                        );
                        tis.insert(term, x); // no hash-consing.

                        //* hash-consing.
                        match ys0.iter().position(|&t| t == term) {
                            None => (),
                            Some(y) => {
                                let y = Id::try_from(y).unwrap();
                                wcode.push(Wir::Get(Ha::Variable(y), x));
                                tis.insert(term, y);
                            }
                        }
                        // */
                    }
                }
                let pi = term.indicator().unwrap();
                let insn = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Put(Ha::List, a)
                } else {
                    Wir::Put(Ha::Structure(pi), a)
                };
                wcode.push(insn);
                wcode.extend(
                    args.iter().map(|term| set_insn(ys0, registers, tis, term)),
                );
                tis.insert(term, a); // no hash-consing.

                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        wcode.push(Wir::Get(Ha::Variable(y), a));
                        tis.insert(term, y);
                    }
                }
                // */
            }
        }
    }

    (wcode, xs)
}

fn set_insn<'term>(
    ys0: &[&pl::Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term pl::Term, Id>,
    term: &'term pl::Term,
) -> Wir<'term> {
    match term {
        term if tis.contains_key(&term) => {
            let v = *tis.get(&term).unwrap();
            Wir::Set(Ar::Variable(v))
        }
        term @ pl::Term::Variable(..) => {
            let v = match ys0.iter().position(|&t| t == term) {
                Some(y) => Id::try_from(y).unwrap(),
                None => {
                    let v = Id::try_from(registers.len()).unwrap();
                    registers.push(None);
                    v
                }
            };
            tis.insert(term, v);
            Wir::Set(Ar::Variable(v))
        }
        pl::Term::Atomic(c) => Wir::Set(Ar::Constant(c)),
        pl::Term::Compound(..) => unreachable!(),
    }
}

fn head_insn<'term>(
    ys0: &[&pl::Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term pl::Term, Id>,
    term: &'term pl::Term,
) -> (Vec<Wir<'term>>, Vec<Id>) {
    let arity = term.arity().unwrap();
    let mut wcode = Vec::new();
    let mut xs = Vec::with_capacity(arity);
    let mut visited = HashSet::new();
    let mut terms = Vec::new();
    for (i, term) in term.args().unwrap().iter().enumerate() {
        let a = Id::try_from(registers.len()).unwrap();
        registers.push(Some(Rg::X(i)));
        xs.push(a);
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            term @ pl::Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a));
            }
            pl::Term::Atomic(c) => wcode.push(Wir::Get(Ha::Constant(c), a)),
            term @ pl::Term::Compound(.., args) => {
                visited.insert(term);
                //* hash-consing.
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a));
                // */
                // tis.insert(term, a); // no hash-consing.
                let pi = term.indicator().unwrap();
                let insn = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Get(Ha::List, a)
                } else {
                    Wir::Get(Ha::Structure(pi), a)
                };
                wcode.push(insn);
                wcode.extend(
                    args.iter()
                        .map(|term| unify_insn(ys0, registers, tis, term)),
                );
                {
                    let mut pdl: Vec<_> = args.iter().rev().collect();
                    while let Some(term) = pdl.pop() {
                        match term {
                            pl::Term::Variable(..) | pl::Term::Atomic(..) => (),
                            term @ pl::Term::Compound(.., args) => {
                                // Doesn't make sense, work.
                                // if tis.contains_key(&term) {
                                //     continue
                                // }
                                pdl.extend(args.iter().rev());
                                terms.push(term)
                            }
                        }
                    }
                    for term in terms.drain(..) {
                        if !match term {
                            pl::Term::Variable(..) | pl::Term::Atomic(..) => {
                                false
                            }
                            term @ pl::Term::Compound(..) => {
                                visited.insert(term)
                            }
                        } {
                            continue;
                        }
                        let x = *tis.get(&term).unwrap();
                        //* hash-consing.
                        match ys0.iter().position(|&t| t == term) {
                            None => (),
                            Some(y) => {
                                let y = Id::try_from(y).unwrap();
                                tis.insert(term, y);
                                wcode.push(Wir::Get(Ha::Variable(y), x))
                            }
                        }
                        // */
                        let pi = term.indicator().unwrap();
                        let insn = if (&**pi.0, pi.1) == (".", 2) {
                            Wir::Get(Ha::List, x)
                        } else {
                            Wir::Get(Ha::Structure(pi), x)
                        };
                        wcode.push(insn);
                        wcode.extend(
                            term.args().unwrap().iter().map(|term| {
                                unify_insn(ys0, registers, tis, term)
                            }),
                        );
                    }
                }
            }
        }
    }

    (wcode, xs)
}

fn unify_insn<'term>(
    ys0: &[&pl::Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term pl::Term, Id>,
    term: &'term pl::Term,
) -> Wir<'term> {
    match term {
        term if tis.contains_key(&term) => {
            let v = *tis.get(&term).unwrap();
            Wir::Uni(Ar::Variable(v))
        }
        term @ pl::Term::Variable(..) => {
            let v = match ys0.iter().position(|&t| t == term) {
                Some(y) => Id::try_from(y).unwrap(),
                None => {
                    let v = Id::try_from(registers.len()).unwrap();
                    registers.push(None);
                    v
                }
            };
            tis.insert(term, v);
            Wir::Uni(Ar::Variable(v))
        }
        pl::Term::Atomic(c) => Wir::Uni(Ar::Constant(c)),
        term @ pl::Term::Compound(..) => {
            let x = Id::try_from(registers.len()).unwrap();
            registers.push(None);
            tis.insert(term, x);
            Wir::Uni(Ar::Variable(x))
        }
    }
}

fn void_optimization<'term>(
    n: usize,
    tis: &HashMap<&pl::Term, Id>,
    ss: &[&pl::Term],
    wcode: &mut Vec<Wir<'term>>,
) {
    let n = Id::try_from(n).unwrap();
    let ss: HashSet<_> = tis
        .iter()
        .filter(|&(&term, &v)| v >= n && ss.contains(&term))
        .map(|(_, &x)| x)
        .collect();
    let mut previous = None;
    let mut iter = mem::replace(wcode, Vec::new()).into_iter();
    loop {
        match match (previous, iter.next()) {
            (None, None) => break,
            (insn, Some(Wir::Put(Ha::Variable(v), a))) if ss.contains(&v) => {
                (insn, Some(Wir::Put(Ha::Variable(a), a)))
            }
            (insn, Some(Wir::Get(Ha::Variable(v), _))) if ss.contains(&v) => {
                (insn, None)
            }
            (Some(Wir::Set(Ar::Void(n))), Some(Wir::Set(Ar::Variable(v))))
                if ss.contains(&v) =>
            {
                (None, Some(Wir::Set(Ar::Void(n + 1))))
            }
            (insn, Some(Wir::Set(Ar::Variable(v)))) if ss.contains(&v) => {
                (insn, Some(Wir::Set(Ar::Void(1))))
            }
            (Some(Wir::Uni(Ar::Void(n))), Some(Wir::Uni(Ar::Variable(v))))
                if ss.contains(&v) =>
            {
                (None, Some(Wir::Uni(Ar::Void(n + 1))))
            }
            (insn, Some(Wir::Uni(Ar::Variable(v)))) if ss.contains(&v) => {
                (insn, Some(Wir::Uni(Ar::Void(1))))
            }
            s => s,
        } {
            (insn, next) => {
                previous = next;
                match insn {
                    Some(insn) => wcode.push(insn),
                    None => (),
                }
            }
        }
    }
}

fn local_pass<'term>(
    n: usize,
    tis: &HashMap<&pl::Term, Id>,
    ys: &[&pl::Term],
    locality: &mut HashMap<Id, Storage>,
    wcode: &mut [Wir<'term>],
) {
    let n = Id::try_from(n).unwrap();
    let ys: HashSet<_> = tis
        .iter()
        .filter_map(|(k, v)| match k {
            term if ys.contains(term) => Some(*v),
            _ => None,
        })
        .collect();
    wcode.iter_mut().for_each(|insn| {
        *insn = match *insn {
            Wir::Put(Ha::Variable(v), _) if !locality.contains_key(&v) => {
                if v < n {
                    locality.insert(v, Storage::Stack);
                } else {
                    locality.insert(v, Storage::Heap);
                }
                return;
            }
            Wir::Put(Ha::Variable(v), a) => {
                if v < n && ys.contains(&v) && locality[&v] == Storage::Stack {
                    // locality.insert(v, Storage::Heap);
                    Wir::Put(Ha::Unsafe(v), a)
                } else {
                    Wir::Put(Ha::Value(v), a)
                }
            }
            Wir::Put(Ha::Structure(_) | Ha::List, x) => {
                locality.insert(x, Storage::Heap);
                return;
            }
            Wir::Put(Ha::Value(_) | Ha::Unsafe(_), _) => unreachable!(),
            Wir::Get(Ha::Variable(v), _) if !locality.contains_key(&v) => {
                locality.insert(v, Storage::Reg);
                return;
            }
            Wir::Get(Ha::Variable(v), a) => Wir::Get(Ha::Value(v), a),
            Wir::Get(Ha::Structure(_) | Ha::List, x) => {
                locality.insert(x, Storage::Heap);
                return;
            }
            Wir::Get(Ha::Value(_) | Ha::Unsafe(_), _) => unreachable!(),
            Wir::Set(Ar::Variable(v)) if !locality.contains_key(&v) => {
                locality.insert(v, Storage::Heap);
                return;
            }
            Wir::Set(Ar::Variable(v)) => match locality[&v] {
                Storage::Heap => Wir::Set(Ar::Value(v)),
                _ => {
                    // locality.insert(v, Storage::Heap);
                    Wir::Set(Ar::Local(v))
                }
            },
            Wir::Set(Ar::Value(_) | Ar::Local(_)) => unreachable!(),
            Wir::Uni(Ar::Variable(v)) if !locality.contains_key(&v) => {
                locality.insert(v, Storage::Heap);
                return;
            }
            Wir::Uni(Ar::Variable(v)) => match locality[&v] {
                Storage::Heap => Wir::Uni(Ar::Value(v)),
                _ => {
                    // locality.insert(v, Storage::Heap);
                    Wir::Uni(Ar::Local(v))
                }
            },
            Wir::Uni(Ar::Value(_) | Ar::Local(_)) => unreachable!(),
            _ => return,
        }
    });
}

fn constraints(
    registers: &[Option<Rg>],
    n: usize,
    has: &[Id],
    gas: &[Id],
    wcode: &[Wir],
) -> Graph {
    let n = Id::try_from(n).unwrap();
    let p = |c| match c {
        Constraint::Put(v) if v >= n => Some(v),
        _ => None,
    };
    let g = |c| match c {
        Constraint::Get(v) if v >= n => Some(v),
        _ => None,
    };
    let mut graph = Graph::new();
    let cs0: Vec<_> = iter::empty()
        .chain(has.iter().rev().map(|&v| [None, Some(Constraint::Put(v))]))
        .chain(wcode.iter().map(|insn| constraint(registers, insn)))
        .chain(gas.iter().rev().map(|&v| [Some(Constraint::Get(v)), None]))
        .collect();
    let mut cs0 = &cs0[..];
    while let Some((c, cs)) = cs0.split_first() {
        for x in (*c).into_iter().flatten().filter_map(p) {
            let vertices = graph.entry(x).or_insert_with(Vertices::new);
            let mut last = None;
            for (i, &c) in cs.iter().enumerate() {
                if c.into_iter().flatten().filter_map(g).any(|v| v == x) {
                    last = Some(i);
                    continue;
                }
                if c.into_iter().flatten().filter_map(p).any(|v| v == x) {
                    break;
                }
            }
            let i = match last {
                Some(i) => i,
                None => continue,
            };
            vertices.extend(
                cs[..i]
                    .iter()
                    // .flat_map(|&c| c.into_iter().filter_map(id))
                    .flat_map(|&c| {
                        if c.into_iter().flatten().filter_map(g).any(|v| v == x)
                        {
                            [None, None].into_iter().flatten()
                        } else {
                            c.into_iter().flatten()
                        }
                    })
                    .filter_map(p)
                    .filter(|&v| v != x),
            );
        }
        cs0 = cs;
    }
    // Make it an undirected graph.
    let mut edges = HashSet::new();
    loop {
        edges.extend(
            graph.iter().flat_map(|(v0, vs)| vs.iter().map(|v| (*v, *v0))),
        );
        if edges.iter().all(|&(v0, v)| edges.contains(&(v, v0))) {
            break;
        }
        edges.drain().for_each(|(v0, v)| {
            graph.entry(v0).or_insert_with(Vertices::new).insert(v);
        });
    }

    graph
}

fn constraint(
    registers: &[Option<Rg>],
    insn: &Wir,
) -> [Option<Constraint<Id>>; 2] {
    // Copy the value of `v` in `a`.
    // Put the value of `v` in `a`.
    // -> Constraint::Get(v), Constraint::Put(a)
    // Uni the value of `a` with `v`.
    // Get the value of `a` in `v`.
    // -> Constraint::Get(a), Constraint::Put(v)
    // Read, Write.
    // Input, Output.
    match *insn {
        Wir::Put(Ha::Variable(v), a) => {
            [Some(Constraint::Put(v)), Some(Constraint::Put(a))]
        }
        Wir::Put(Ha::Value(v), a) => {
            [Some(Constraint::Get(v)), Some(Constraint::Put(a))]
        }
        Wir::Put(Ha::Unsafe(y), a) => {
            [Some(Constraint::Get(y)), Some(Constraint::Put(a))]
        }
        Wir::Put(Ha::Structure(_) | Ha::List | Ha::Constant(_), x) => {
            [None, Some(Constraint::Put(x))]
        }
        Wir::Get(Ha::Variable(v), a) => {
            [Some(Constraint::Get(a)), Some(Constraint::Put(v))]
        }
        Wir::Get(Ha::Value(v), a) => {
            [Some(Constraint::Get(a)), Some(Constraint::Get(v))]
        }
        Wir::Get(Ha::Unsafe(_), _) => {
            panic!("Unexpected unsafe")
        }
        Wir::Get(Ha::Structure(_) | Ha::List | Ha::Constant(_), x) => {
            [None, Some(Constraint::Get(x))]
        }
        Wir::Set(Ar::Variable(v)) => [None, Some(Constraint::Put(v))],
        Wir::Set(Ar::Value(v) | Ar::Local(v)) => {
            [None, Some(Constraint::Get(v))]
        }
        Wir::Set(Ar::Void(_) | Ar::Constant(_)) => [None, None],
        Wir::Uni(Ar::Variable(v)) => [None, Some(Constraint::Put(v))],
        Wir::Uni(Ar::Value(v) | Ar::Local(v)) => {
            [None, Some(Constraint::Get(v))]
        }
        Wir::Uni(Ar::Void(_) | Ar::Constant(_)) => [None, None],
        Wir::Cut(Cut::Block | Cut::Neck) => [None, None],
        Wir::Cut(Cut::Down(v)) => {
            let v = registers.iter().position(|&v0| v0 == Some(v)).unwrap();
            let v = Id::try_from(v).unwrap();
            [None, Some(Constraint::Get(v))]
        }
        Wir::Cut(Cut::Get(v)) => {
            let v = registers.iter().position(|&v0| v0 == Some(v)).unwrap();
            let v = Id::try_from(v).unwrap();
            [None, Some(Constraint::Put(v))]
        }
        Wir::Cut(Cut::Set(v)) => {
            let v = registers.iter().position(|&v0| v0 == Some(v)).unwrap();
            let v = Id::try_from(v).unwrap();
            [None, Some(Constraint::Get(v))]
        }
        Wir::Ctl(_) => [None, None],
    }
}

fn colorings(
    registers: &[Option<Rg>],
    arity: usize,
    graph: &Graph,
) -> Vec<HashMap<Id, usize>> {
    // TODO: test chordality and study more.
    let mut vcolorss = Vec::new();
    if graph.is_empty() {
        vcolorss.push(HashMap::new());
        return vcolorss;
    }
    // Source: https://en.wikipedia.org/wiki/Degeneracy_(graph_theory)#Algorithms
    let pog = |graph: &Graph| -> (usize, Vec<Id>) {
        let mut d = HashMap::new();
        let mut _d = HashMap::with_capacity(graph.len());
        for (vertex, neighbors) in graph.iter() {
            let len = neighbors.iter().count();
            d.entry(len).or_insert_with(Vec::new).push(*vertex);
            _d.insert(*vertex, len);
        }
        d.values_mut().for_each(|vertices| vertices.sort());
        let mut l = Vec::with_capacity(graph.len());
        let mut k = 0;
        for _ in 0..graph.len() {
            let i = d
                .iter()
                .filter(|(_, vertices)| !vertices.is_empty())
                .map(|(&i, _)| i)
                .min()
                .unwrap();
            k = cmp::max(k, i);
            // Take the maximum from sorted list.
            let vertex = d.get_mut(&i).unwrap().pop().unwrap();
            // Reverse at the end.
            l.push(vertex);
            // l.insert(0, vertex);
            let neighbors = &graph[&vertex];
            neighbors.iter().filter(|vertex| !l.contains(vertex)).for_each(
                |w| {
                    let i = _d[w];
                    *_d.get_mut(w).unwrap() -= 1;
                    d.get_mut(&i).unwrap().retain(|v| v != w);
                    let vertices = d.entry(i - 1).or_insert_with(Vec::new);
                    let i = vertices.binary_search(w).unwrap_err();
                    vertices.insert(i, *w);
                },
            );
        }
        l.reverse();
        (k, l)
    };
    let (k, ordering) = pog(graph);
    let mut vcolors = HashMap::with_capacity(graph.len());
    registers
        .iter()
        .enumerate()
        .filter_map(|(v, &reg)| match reg {
            Some(Rg::X(n)) => Some((v, n)),
            _ => None,
        })
        .for_each(|(v, c)| {
            let v = Id::try_from(v).unwrap();
            vcolors.insert(v, c);
        });
    //*
    if false
        && (cmp::max(cmp::max(arity, k) + 1, 2) as f64).log2()
            * (graph.len() as f64)
            <= 10.0
    {
        let min = if k > 0 { k - 1 } else { 0 };
        let max = cmp::max(arity, k) + 1;
        // TODO: Avoid brute force
        // Do some pre-coloring that would minimizes the code size.
        // Brute force.
        for n in min..max + 1 {
            brutec(n, graph, &mut vcolorss, &mut vcolors);
        }
    }
    // */
    if vcolorss.is_empty() {
        /*
        let mcs = |graph: &HashMap<Id, HashSet<Id>>| -> HashMap<usize, Id> {
            // Page 5 of Register Allocation via Coloring of Chordal Graphs
            let mut lambda: HashMap<_, _> =
                graph.keys().map(|&v| (v, 0)).collect();
            let mut vertices: HashSet<_> = graph.keys().cloned().collect();
            let mut sigma = HashMap::new();
            let n = graph.len();
            for i in 0..n {
                let max = vertices.iter().map(|v| lambda[v]).max().unwrap();
                let vertex = *vertices
                    .iter()
                    .filter(|&v| lambda[v] == max)
                    .max() // Alternative `min`, `next` for random order.
                    .unwrap();
                sigma.insert(i, vertex);
                graph[&vertex]
                    .iter()
                    .filter(|v| vertices.contains(v))
                    .for_each(|v| *lambda.get_mut(v).unwrap() += 1);
                vertices.remove(&vertex);
            }
            sigma
        };

        let seo = mcs(graph);
        let mut sigma: Vec<_> = seo.iter().map(|(&l, &ku)| (l, ku)).collect();
        sigma.sort();
        sigma.reverse();
        let vertices: Vec<_> =
            sigma.into_iter().map(|(_, vertex)| vertex).collect();
        if ordering != vertices {
            eprintln!("graph: {:?}", graph);
            eprintln!("simplicial elimination ordering: {:?}", seo);
            eprintln!("ordering: {} {:?} {:?}", k, ordering, vertices);
        }
        // */
        for vertex in ordering.iter() {
            if vcolors.get(vertex).is_some() {
                continue;
            }
            for color in 0.. {
                if !graph[vertex]
                    .iter()
                    .filter_map(|v| vcolors.get(v))
                    .any(|&c| c == color)
                {
                    vcolors.insert(*vertex, color);
                    break;
                }
            }
        }
        vcolorss.push(vcolors);
    }
    debug_assert!(!vcolorss.iter().any(|vcolors| vcolors.is_empty()));
    debug_assert!(!vcolorss.iter().any(|vcolors| graph.iter().any(
        |(v, vs)| {
            let c = vcolors[v];
            vs.iter().any(|v| vcolors[v] == c)
        }
    )));

    vcolorss
}

fn brutec(
    n: usize,
    graph: &Graph,
    vcolorss: &mut Vec<HashMap<Id, usize>>,
    vcolors: &mut HashMap<Id, usize>,
) {
    match graph.iter().find(|&(v, _)| vcolors.get(v).is_none()) {
        None => {
            /*
            if !graph.iter().any(|(v, vs)| {
                let c = vcolors[v];
                vs.iter().any(|v| vcolors[v] == c)
            }) && !vcolorss.iter().any(|vc| vc == vcolors)
            {
                vcolorss.push(vcolors.clone())
            }
            // */
            if !vcolorss.iter().any(|vc| vc == vcolors) {
                vcolorss.push(vcolors.clone())
            }
        }
        Some((vertex, neighbors)) => {
            for c in 0..n {
                if !neighbors
                    .iter()
                    .filter(|&v| vcolors.get(v).is_some())
                    .any(|v| vcolors[v] == c)
                {
                    vcolors.insert(*vertex, c);
                    brutec(n, graph, vcolorss, vcolors);
                }
            }
            vcolors.remove(vertex);
        }
    }
}

fn nop_optimization(
    registers: &[Option<Rg>],
    colors: &HashMap<Id, Rg>,
    wcode: &mut Vec<Wir>,
) {
    let nop = |insn: &Wir| -> bool {
        match *insn {
            Wir::Put(Ha::Value(v), a) => colors[&v] != colors[&a],
            Wir::Get(Ha::Variable(v), a) => colors[&v] != colors[&a],
            _ => true,
        }
    };
    wcode.retain(nop);

    let p = |c| match c {
        Constraint::Put(v) => Some(v),
        _ => None,
    };
    let mut indices = Vec::new();
    for i in 0..wcode.len() {
        let (v, a) = match &wcode[i] {
            Wir::Get(Ha::Variable(v), a) => (colors[v], colors[a]),
            _ => continue,
        };
        let j = match wcode[i + 1..].iter().position(|insn| match insn {
            Wir::Put(Ha::Value(w), b) => colors[w] == v && colors[b] == a,
            _ => false,
        }) {
            Some(j) => i + j,
            None => continue,
        };
        if !wcode[i + 1..j + 1]
            .iter()
            .flat_map(|insn| constraint(registers, insn).into_iter().flatten())
            .filter_map(p)
            .any(|v| colors[&v] == a)
        {
            indices.push(j + 1);
        }
    }
    for i in indices.into_iter().rev() {
        wcode.remove(i);
    }
}
