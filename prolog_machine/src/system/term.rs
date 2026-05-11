use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::cmp::Ordering;

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity};
use crate::{Machine, Pa, Pi};
use crate::{addr, arity, cell};

fn cmp(
    mchn: &Machine,
    mut a0: Addr,
    mut a1: Addr,
) -> (Option<bool>, Option<Ordering>) {
    use hashbrown::HashSet;

    fn atom<'a, 'b: 'a>(mchn: &'b Machine, name: &'a con::Atom) -> &'a str {
        match name.get_tiny() {
            Some(name) => name,
            None => mchn.get_atom(name).unwrap(),
        }
    }
    let mut visited = HashSet::new();
    let mut pdl = Vec::new();
    let (mut equal, mut ordering) = (Some(true), Some(Ordering::Equal));
    loop {
        'cmp: {
            use crate::cell::con::atom::Atom;
            use crate::debug::P;

            let (a0, a1) = (mchn.deref(a0), mchn.deref(a1));
            if a0 == a1 {
                break 'cmp;
            }
            let (cell0, cell1) = (*mchn.store(a0), *mchn.store(a1));
            if cell0 == cell1 {
                break 'cmp;
            }
            match (cell0.tag(), cell1.tag()) {
                (cell::Ref, _) | (_, cell::Ref) => {
                    equal = None;
                    ordering = None;
                }
                (cell::Con, cell::Con) => {
                    equal = Some(false);
                    if ordering.is_none() {
                        break 'cmp;
                    }
                    let c0 = unsafe { con::from_raw(cell0.value()) };
                    let c1 = unsafe { con::from_raw(cell1.value()) };
                    ordering = Some(P(mchn, c0).cmp(&P(mchn, c1)));
                    /*
                    let ord = c0.tag().cmp(&c1.tag());
                    ordering = Some(ord);
                    if ord != Ordering::Equal {
                        break 'cmp;
                    }
                    let ord = match (c0.tag(), c1.tag()) {
                        (con::Flt, con::Flt) => {
                            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
                            let flt1 = unsafe { con::flt::from_raw(c1.value()) };
                            {
                                let flt0 = mchn.get_flt(&flt0).unwrap();
                                let flt1 = mchn.get_flt(&flt1).unwrap();
                                flt0.cmp(flt1)
                            }
                        }
                        (con::Int, con::Int) => {
                            use prolog as pl;
                            let int0 = unsafe { con::int::from_raw(c0.value()) };
                            let int1 = unsafe { con::int::from_raw(c1.value()) };
                            match (int0.get_tiny(), int1.get_tiny()) {
                                (Some(int0), Some(int1)) => int0.cmp(&int1),
                                (Some(int0), None) => {
                                    let int0 = pl::Int::from(int0);
                                    let int1 = mchn.get_int(&int1).unwrap();
                                    int0.cmp(int1)
                                }
                                (None, Some(int1)) => {
                                    let int0 = mchn.get_int(&int0).unwrap();
                                    let int1 = pl::Int::from(int1);
                                    int0.cmp(&int1)
                                }
                                (None, None) => {
                                    let int0 = mchn.get_int(&int0).unwrap();
                                    let int1 = mchn.get_int(&int1).unwrap();
                                    int0.cmp(int1)
                                }
                            }
                        }
                        (con::Atom, con::Atom) => {
                            let atom0 = unsafe {
                                con::atom::from_raw(c0.value())
                            };
                            let atom1 = unsafe {
                                con::atom::from_raw(c1.value())
                            };
                            let atom0 = atom(mchn, &atom0);
                            let atom1 = atom(mchn, &atom1);
                            atom0.cmp(&atom1)
                        }
                        _ => unreachable!(),
                    };
                    debug_assert!(ord != Ordering::Equal);
                    ordering = Some(ord);
                    // */
                }
                (cell::Con, cell::Lis | cell::Str) => {
                    equal = Some(false);
                    if ordering.is_none() {
                        break 'cmp;
                    }
                    ordering = Some(Ordering::Less);
                }
                (cell::Lis, cell::Lis) => {
                    let (a2, a3) = if a0 < a1 { (a0, a1) } else { (a1, a0) };
                    if !visited.insert((a2, a3)) {
                        break 'cmp;
                    }
                    let i0 = cell0.value() as usize;
                    let i1 = cell1.value() as usize;
                    let arity = 2;
                    pdl.extend(
                        (0..arity)
                            .map(|i| (addr::heap(i0 + i), addr::heap(i1 + i)))
                            .rev(),
                    )
                }
                (cell::Lis, cell::Str) => {
                    let i1 = cell1.value() as usize;
                    let cell1 = mchn.heap[i1];
                    debug_assert_eq!(cell1.tag(), cell::Con);
                    let c1 = unsafe { con::from_raw(cell1.value()) };
                    debug_assert_eq!(c1.tag(), con::Atom);
                    let pi1 = unsafe { con::pi::from_raw(c1.value()) };
                    {
                        equal = Some(false);
                        if ordering.is_none() {
                            break 'cmp;
                        }
                        let (name0, arity0) = (Atom::try_from(".").unwrap(), 2);
                        let (name1, arity1) = (pi1.name(), *pi1.arity());
                        ordering = Some(
                            arity0
                                .cmp(&arity1)
                                .then(P(mchn, name0).cmp(&P(mchn, name1))),
                        );
                        // let (name0, arity0) = (".", 2);
                        // let (name1, arity1) = pi1.into();
                        // let name1 = atom(mchn, &name1);
                        // ordering =
                        //     Some(arity0.cmp(&arity1).then(name0.cmp(&name1)));
                    }
                }
                (cell::Str, cell::Str) => {
                    let (a2, a3) = if a0 < a1 { (a0, a1) } else { (a1, a0) };
                    if !visited.insert((a2, a3)) {
                        break 'cmp;
                    }
                    let i0 = cell0.value() as usize;
                    let i1 = cell1.value() as usize;
                    let cell0 = mchn.heap[i0];
                    let cell1 = mchn.heap[i1];
                    debug_assert_eq!(cell0.tag(), cell::Con);
                    debug_assert_eq!(cell1.tag(), cell::Con);
                    let c0 = unsafe { con::from_raw(cell0.value()) };
                    let c1 = unsafe { con::from_raw(cell1.value()) };
                    debug_assert_eq!(c0.tag(), con::Atom);
                    debug_assert_eq!(c1.tag(), con::Atom);
                    let pi0 = unsafe { con::pi::from_raw(c0.value()) };
                    let pi1 = unsafe { con::pi::from_raw(c1.value()) };
                    if pi0 != pi1 {
                        equal = Some(false);
                        if ordering.is_none() {
                            break 'cmp;
                        }
                        let (name0, arity0) = (pi0.name(), pi0.arity());
                        let (name1, arity1) = (pi1.name(), pi1.arity());
                        let name0 = atom(mchn, &name0);
                        let name1 = atom(mchn, &name1);
                        ordering =
                            Some(arity0.cmp(&arity1).then(name0.cmp(name1)));
                        break 'cmp;
                    }
                    let arity = *pi0.arity() as usize;
                    pdl.extend(
                        (1..arity + 1)
                            .map(|i| (addr::heap(i0 + i), addr::heap(i1 + i)))
                            .rev(),
                    )
                }
                (cell::Str, cell::Lis) => {
                    let i0 = cell0.value() as usize;
                    let cell0 = mchn.heap[i0];
                    debug_assert_eq!(cell0.tag(), cell::Con);
                    let c0 = unsafe { con::from_raw(cell0.value()) };
                    debug_assert_eq!(c0.tag(), con::Atom);
                    let pi0 = unsafe { con::pi::from_raw(c0.value()) };
                    {
                        equal = Some(false);
                        if ordering.is_none() {
                            break 'cmp;
                        }
                        let (name0, arity0) = (pi0.name(), *pi0.arity());
                        let name0 = atom(mchn, &name0);
                        let (name1, arity1) = (".", 2);
                        ordering =
                            Some(arity0.cmp(&arity1).then(name0.cmp(name1)));
                    }
                }
                (cell::Lis | cell::Str, cell::Con) => {
                    equal = Some(false);
                    if ordering.is_none() {
                        break 'cmp;
                    }
                    ordering = Some(Ordering::Greater);
                }
            }
        }
        if equal == Some(false) {
            break;
        }
        (a0, a1) = match pdl.pop() {
            Some((a0, a1)) => (a0, a1),
            None => break,
        }
    }
    (equal, ordering)
}

pub(super) fn from_chars(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$term_from_chars", 6);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let syntax_err = |mchn: &mut Machine, reason: &str| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let reason = mchn.mk_atom(reason).unwrap();
        let cell = mchn.syntax_error(reason, pi);
        Some(mchn.throw(cell))
    };
    let addrs_from = |a0: Addr| -> (Vec<Addr>, Addr) {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    mchn.deref(addr::heap(i + 1))
                }
                _ => break,
            }
        }
        (addrs, a)
    };
    let skip = |mchn: &Machine, n: usize, a: Addr| -> Addr {
        let mut a = mchn.deref(a);
        for _ in 0..n {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Ref => break,
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    mchn.deref(addr::heap(i + 1))
                }
                cell::Str => unreachable!(),
            }
        }
        a
    };
    let a4 = mchn.deref(addr::reg(4));
    let (addrs, tail) = addrs_from(a4);
    'tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            break 'tail;
        }
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        if atom.get_tiny() != Some("[]") {
            return fail(mchn);
        }
    }
    if addrs.iter().copied().any(|a| {
        let cell = *mchn.store(a);
        if let cell::Ref = cell.tag() {
            return false;
        }
        let cell::Con = cell.tag() else { return true };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return true };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let atom = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        atom.chars().count() != 1
    }) {
        return fail(mchn);
    }
    '_tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            return instantiation_err(mchn);
        }
    }
    if addrs.iter().copied().any(|a| {
        let cell = *mchn.store(a);
        cell.tag() == cell::Ref
    }) {
        return instantiation_err(mchn);
    }
    let string: String = addrs
        .into_iter()
        .map(|a| {
            let cell = *mchn.store(a);
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let atom = match atom.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            let mut iter = atom.chars();
            let c = iter.next().unwrap();
            assert_eq!(iter.next(), None);
            c
        })
        .collect();
    // let cell = *mchn.store(tail);
    // match cell.tag() {
    //     cell::Ref => {
    //         if tail == a4 {
    //             return instantiation_err(mchn);
    //         }
    //     }
    //     cell::Con => {
    //         let c = unsafe { cell::con::from_raw(cell.value()) };
    //         assert_eq!(c.tag(), cell::con::Atom);
    //         let atom = unsafe { cell::con::atom::from_raw(c.value()) };
    //         assert_eq!(atom.get_tiny().unwrap(), "[]");
    //     }
    //     _ => unreachable!(),
    // }
    let (term, pos) = {
        use prolog::Parser;
        use prolog::lexer;
        use prolog::lexer::Token;

        let mut str = &*string;
        let mut tokens = Vec::new();
        let (str, error) = loop {
            str = match lexer::read_token(str) {
                Ok((token @ Token::End, str)) => {
                    tokens.push(token);
                    break (str, None);
                }
                Ok((token, str)) => {
                    tokens.push(token);
                    str
                }
                Err(e) => break (str, Some(e)),
            }
            // str = match lexer::read_token(str) {
            //     Ok((token, str)) => match token {
            //         Some(token) => {
            //             if let Token::End = token {
            //                 tokens.push(token);
            //                 break (str, None);
            //             } else {
            //                 tokens.push(token);
            //                 str
            //             }
            //         }
            //         None => break (str, Some(lexer::Error::UnexpectedEof)),
            //     },
            //     Err(e) => break (str, Some(e)),
            // }
        };
        if let Some(e) = error {
            if let lexer::Error::UnexpectedEof = e {
                if tokens.is_empty() {
                    return fail(mchn);
                }
            }
            log::debug!("tokens: {:?} {:?} {:?}", tokens, str, e);
            return syntax_err(mchn, &*e.to_string());
        }
        for token in tokens.iter() {
            match token {
                Token::Float(n) => match n.to_f64().unwrap() {
                    f if f.is_subnormal() => {
                        return syntax_err(mchn, "float_underflow");
                    }
                    f if f.is_infinite() => {
                        return syntax_err(mchn, "float_overflow");
                    }
                    f if f.is_finite() => (),
                    _ => unreachable!(),
                },
                _ => (),
            }
        }
        let mut parser = Parser::new(&mchn.ops, mchn.flags.double_quotes);
        let (result, tokens) = parser.read_term(tokens);
        match result {
            Ok(term) => (term, string.len() - str.len()),
            Err(e) => {
                log::debug!("tokens: {:?}", tokens);
                return syntax_err(mchn, &*e.to_string());
            }
        }
    };
    let (cell, vs, vs0, vns) = match mchn.term_to_heap(term) {
        Ok(result) => result,
        Err(cell) => {
            // let cell = mchn.syntax_error(reason, pi);
            return Some(mchn.throw(cell));
        }
    };
    mchn.regs[6] = cell;
    mchn.unify(addr::reg(0), addr::reg(6));
    if mchn.fail {
        return None;
    }
    let nil = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    let mut list = nil;
    for &var in vs.iter().rev() {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[var, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[6] = list;
    mchn.unify(addr::reg(1), addr::reg(6));
    if mchn.fail {
        return None;
    }
    let mut cells = Vec::with_capacity(vns.len());
    let equal = {
        let name = cell::con::Atom::try_from("=").unwrap();
        let arity = Arity::try_from(2).unwrap();
        cell::from_pi(Pi::from((name, arity)))
    };
    for v in vs.iter().rev() {
        let (name, var) = match vns.iter().find(|(_, v0)| *v0 == v) {
            Some((name, var)) => (&**name, *var),
            None => continue,
        };
        let name = {
            let name = mchn.mk_atom(name).unwrap();
            cell::from_con(cell::con::from_atom(name))
        };
        let h = mchn.h;
        let cell = cell::from_str(h + 1);
        mchn.heap.extend_from_slice(&[cell, equal]);
        mchn.h += 2;
        mchn.heap.extend_from_slice(&[name, var]);
        mchn.h += 2; // Arity.
        cells.push(cell);
    }
    let mut list = nil;
    for cell in cells {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[6] = list;
    mchn.unify(addr::reg(2), addr::reg(6));
    if mchn.fail {
        return None;
    }
    let singles: Vec<_> = vns.iter().filter(|&(_, v)| vs0[v] <= 1).collect();
    let mut cells = Vec::with_capacity(singles.len());
    for v in vs.iter().rev() {
        let (name, var) = match singles.iter().find(|(_, v0)| *v0 == v) {
            Some((name, var)) => (&***name, *(*var)),
            None => continue,
        };
        let name = {
            let name = mchn.mk_atom(name).unwrap();
            cell::from_con(cell::con::from_atom(name))
        };
        let h = mchn.h;
        let cell = cell::from_str(h + 1);
        mchn.heap.extend_from_slice(&[cell, equal]);
        mchn.h += 2;
        mchn.heap.extend_from_slice(&[name, var]);
        mchn.h += 2; // Arity.
        cells.push(cell);
    }
    let mut list = nil;
    for cell in cells {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[6] = list;
    mchn.unify(addr::reg(3), addr::reg(6));
    if mchn.fail {
        return None;
    }
    let n = string[..pos].chars().count();
    mchn.regs[6] = cell::from_ref(skip(mchn, n, addr::reg(4)));
    mchn.unify(addr::reg(5), addr::reg(6));
    None
}

use alloc::borrow::Cow;
// use alloc::fmt;

mod canonically {
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use core::fmt;
    use core::fmt::Write;
    use core::write;

    use hashbrown::HashMap;

    use self::cell::con;
    use crate::debug::P;
    use crate::{Addr, Machine};
    use crate::{addr, cell};

    struct State<'a, T> {
        mchn: &'a Machine,
        squote: bool,
        refs: &'a [(Addr, con::Atom)],
        buf: &'a mut T,

        acyclic: bool,
        // pdl: Vec<Addr>,
        // stack: Vec<(usize, Addr)>,
        // visited: HashMap<Addr, usize>,
    }

    // pub(super) fn state<'a>(mchn: &'a mut Machine) -> State {
    //     state.write_term(buf, refs, a)
    //     write(buf, (mchn, squote, refs, a)
    // }

    pub(super) fn write<'a, T: Write>(
        buf: &'a mut T,
        mchn: &'a mut Machine,
        squote: bool,
        refs: &'a [(Addr, con::Atom)],
        a: Addr,
    ) -> fmt::Result {
        let acyclic = mchn.is_acyclic(a);
        // let pdl = Vec::new();
        // let stack = Vec::new();
        // let visited = HashMap::new();
        let mut state = State {
            mchn: &*mchn,
            squote,
            refs,
            buf,
            acyclic,
            // pdl,
            // stack,
            // visited,
        };
        state.write_term(a)
    }

    impl<'a, T: Write> State<'a, T> {
        fn write_term(&mut self, mut a: Addr) -> fmt::Result {
            let ss = |start, size| start..start + size;
            let mut visited = HashMap::new();
            let mut stack = Vec::new();
            let mut pdl = Vec::new();
            loop {
                'out: {
                    let a = self.mchn.deref(a);
                    let cell = *self.mchn.store(a);
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            self.write_ref(a)?;
                        }
                        cell::Con => {
                            let c = unsafe { con::from_raw(cell.value()) };
                            self.write_con(c)?;
                        }
                        cell::Lis => {
                            let cmp = super::super::extralogical::cmp;
                            let eq = |a0, a1| cmp(self.mchn, a0, a1).is_eq();
                            // let acyclic = acyclic || mchn.is_acyclic(a);
                            let i = cell.value() as usize;
                            let choice = if !self.acyclic
                                && (visited.contains_key(&a)
                                    || visited.keys().any(|&a0| eq(a0, a)))
                            {
                                // TODO: Investigate this leap of faith.
                                self.refs.iter().find(|&&(a0, _)| eq(a0, a))
                            } else {
                                None
                            };
                            if let Some((_, name)) = choice {
                                write!(self.buf, "{}", &*P(self.mchn, name))?;
                            } else {
                                *visited.entry(a).or_insert(0) += 1;
                                let arity = 2;
                                let name = ".";
                                // let (name, quote) =
                                //     super::squote((name, self.squote));
                                let (name, quote) = (name, self.squote);
                                if quote {
                                    write!(self.buf, "'{}'(", name)?;
                                } else {
                                    write!(self.buf, "{}(", name)?;
                                }
                                stack.push((arity - 1, a));
                                pdl.extend(ss(i, arity).map(addr::heap).rev());
                                break 'out;
                            }
                        }
                        cell::Str => {
                            let cmp = super::super::extralogical::cmp;
                            let eq = |a0, a1| cmp(self.mchn, a0, a1).is_eq();
                            // let acyclic = acyclic || mchn.is_acyclic(a);
                            let i = cell.value() as usize;
                            let choice = if !self.acyclic
                                && (visited.contains_key(&a)
                                    || visited.keys().any(|&a0| eq(a0, a)))
                            {
                                // TODO: Investigate this leap of faith.
                                self.refs.iter().find(|&&(a0, _)| eq(a0, a))
                            } else {
                                None
                            };
                            if let Some((_, name)) = choice {
                                write!(self.buf, "{}", &*P(self.mchn, name))?;
                            } else {
                                *visited.entry(a).or_insert(0) += 1;
                                let cell = self.mchn.heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                let arity = *pi.arity() as usize;
                                let name = pi.name();
                                // let name = match name.get_tiny() {
                                //     Some(name) => name,
                                //     None => &*self.mchn.get_atom(&name).unwrap(),
                                // };
                                let name = &*P(self.mchn, &name);
                                let name = Cow::from(name);
                                let (name, quote) =
                                    super::squote((name, self.squote));
                                if quote {
                                    write!(self.buf, "'{}'(", name)?;
                                } else {
                                    write!(self.buf, "{}(", name)?;
                                }
                                stack.push((arity - 1, a));
                                pdl.extend(
                                    ss(i + 1, arity).map(addr::heap).rev(),
                                );
                                break 'out;
                            }
                        }
                    }
                    while let Some((arity, _)) = stack.last_mut() {
                        if *arity == 0 {
                            write!(self.buf, ")")?;
                            let (_, a) = stack.pop().unwrap();
                            let n = visited.get_mut(&a).unwrap();
                            *n -= 1;
                            if *n == 0 {
                                visited.remove(&a);
                            }
                        } else {
                            *arity -= 1;
                            write!(self.buf, ",")?;
                            break;
                        }
                    }
                }
                a = match pdl.pop() {
                    Some(a) => a,
                    None => break,
                }
            }
            Ok(())
        }

        // fn write_term(&mut self, a: Addr) -> fmt::Result {
        //     self.pdl.push(a);
        //     while let Some(a) = self.pdl.pop() {
        //         let a = self.mchn.deref(a);
        //         let cell = *self.mchn.store(a);
        //         match cell.tag() {
        //             cell::Ref => {
        //                 let a = unsafe { addr::from_raw(cell.value()) };
        //                 self.write_ref(a)?;
        //             }
        //             cell::Con => {
        //                 let c = unsafe { con::from_raw(cell.value()) };
        //                 self.write_con(c)?;
        //             }
        //             cell::Lis => {
        //                 let i = cell.value() as usize;
        //                 if self.write_lis(a, i)? {
        //                     continue;
        //                 }
        //             }
        //             cell::Str => {
        //                 let i = cell.value() as usize;
        //                 if self.write_str(a, i)? {
        //                     continue;
        //                 }
        //             }
        //         }
        //         while let Some((arity, _)) = self.stack.last_mut() {
        //             if *arity == 0 {
        //                 write!(self.buf, ")")?;
        //                 let (_, a) = self.stack.pop().unwrap();
        //                 let n = self.visited.get_mut(&a).unwrap();
        //                 *n -= 1;
        //                 if *n == 0 {
        //                     self.visited.remove(&a);
        //                 }
        //             } else {
        //                 *arity -= 1;
        //                 write!(self.buf, ",")?;
        //                 break;
        //             }
        //         }
        //     }
        //     Ok(())
        // }

        fn write_ref(&mut self, a: Addr) -> fmt::Result {
            let (_, name) = self.refs.iter().find(|&&(a0, _)| a0 == a).unwrap();
            write!(self.buf, "{}", &*P(self.mchn, name))
        }

        fn write_con(&mut self, c: con::Con) -> fmt::Result {
            match c.tag() {
                con::Flt => {
                    let flt = unsafe { con::flt::from_raw(c.value()) };
                    let flt = self.mchn.get_flt(&flt).unwrap();
                    write!(self.buf, "{}", flt)
                }
                con::Int => {
                    let int = unsafe { con::int::from_raw(c.value()) };
                    match int.get_tiny() {
                        Some(int) => write!(self.buf, "{}", int),
                        None => {
                            let int = self.mchn.get_int(&int).unwrap();
                            write!(self.buf, "{}", int)
                        }
                    }
                }
                con::Atom => {
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    let atom = match atom.get_tiny() {
                        Some(atom) => atom,
                        None => &**self.mchn.get_atom(&atom).unwrap(),
                    };
                    let atom = Cow::from(atom);
                    let (atom, quote) = super::squote((atom, self.squote));
                    if quote {
                        write!(self.buf, "'{}'", atom)
                    } else {
                        write!(self.buf, "{}", atom)
                    }
                }
            }
        }

        // fn write_lis(&mut self, a: Addr, i: usize) -> Result<bool, fmt::Error> {
        //     let eq = |a0, a1| {
        //         super::super::extralogical::cmp(self.mchn, a0, a1).is_eq()
        //     };
        //     let ss = |start, size| start..start + size;
        //     let choice = if !self.acyclic
        //         && (self.visited.contains_key(&a)
        //             || self.visited.keys().any(|&a0| eq(a0, a)))
        //     {
        //         // TODO: Investigate this leap of faith.
        //         self.refs.iter().find(|&&(a0, _)| eq(a0, a))
        //     } else {
        //         None
        //     };
        //     if let Some((_, name)) = choice {
        //         write!(self.buf, "{}", &*P(self.mchn, name))?;
        //         Ok(false)
        //     } else {
        //         *self.visited.entry(a).or_insert(0) += 1;
        //         let (name, arity) = (".", 2);
        //         // let (name, quote) =
        //         //     super::squote((name, self.squote));
        //         let (name, quote) = (name, self.squote);
        //         if quote {
        //             write!(self.buf, "'{}'(", name)?;
        //         } else {
        //             write!(self.buf, "{}(", name)?;
        //         }
        //         self.stack.push((arity - 1, a));
        //         self.pdl.extend(ss(i, arity).map(addr::heap).rev());
        //         Ok(true)
        //     }
        // }

        // fn write_str(&mut self, a: Addr, i: usize) -> Result<bool, fmt::Error> {
        //     let eq = |a0, a1| {
        //         super::super::extralogical::cmp(self.mchn, a0, a1).is_eq()
        //     };
        //     let ss = |start, size| start..start + size;
        //     let choice = if !self.acyclic
        //         && (self.visited.contains_key(&a)
        //             || self.visited.keys().any(|&a0| eq(a0, a)))
        //     {
        //         // TODO: Investigate this leap of faith.
        //         self.refs.iter().find(|&&(a0, _)| eq(a0, a))
        //     } else {
        //         None
        //     };
        //     if let Some((_, name)) = choice {
        //         write!(self.buf, "{}", &*P(self.mchn, name))?;
        //         Ok(false)
        //     } else {
        //         *self.visited.entry(a).or_insert(0) += 1;
        //         let cell = self.mchn.heap[i];
        //         debug_assert_eq!(cell.tag(), cell::Con);
        //         let c = unsafe { con::from_raw(cell.value()) };
        //         debug_assert_eq!(c.tag(), con::Atom);
        //         let pi = unsafe { con::pi::from_raw(c.value()) };
        //         let (name, arity) = (pi.name(), *pi.arity() as usize);
        //         // let name = match name.get_tiny() {
        //         //     Some(name) => name,
        //         //     None => &*mchn.get_atom(&name).unwrap(),
        //         // };
        //         let name = &*P(self.mchn, &name);
        //         let name = Cow::from(name);
        //         let (name, quote) = super::squote((name, self.squote));
        //         if quote {
        //             write!(self.buf, "'{}'(", name)?;
        //         } else {
        //             write!(self.buf, "{}(", name)?;
        //         }
        //         self.stack.push((arity - 1, a));
        //         self.pdl.extend(ss(i + 1, arity).map(addr::heap).rev());
        //         Ok(true)
        //     }
        // }
    }
}

mod operationally {
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use core::fmt;
    use core::fmt::Write;
    use core::write;

    use hashbrown::HashMap;
    use prolog::ops::{Priority, Specifier};

    use self::cell::con;
    use crate::debug::P;
    use crate::{Addr, Machine};
    use crate::{addr, cell};

    #[derive(Clone, Copy, PartialEq)]
    enum Side {
        Left,
        Right,
    }

    pub(crate) struct State<'a, T> {
        mchn: &'a Machine,
        refs: &'a [(Addr, con::Atom)],
        squote: bool,
        dquote: bool,
        buf: &'a mut T,

        acyclic: bool,
        last: char,
        prefix: bool,
        minus: bool,
        side: Side,
        visited: HashMap<Addr, usize>,
    }

    pub(super) fn write<'a, T: Write>(
        buf: &'a mut T,
        mchn: &'a mut Machine,
        squote: bool,
        dquote: bool,
        refs: &'a [(Addr, con::Atom)],
        a: Addr,
    ) -> fmt::Result {
        let acyclic = mchn.is_acyclic(a);
        let last = ' ';
        let prefix = false;
        let minus = false;
        let side = Side::Right;
        let visited = HashMap::new();
        let sp = (None, Priority::try_from(1200).unwrap());
        let mut state = State {
            mchn: &*mchn,
            squote,
            dquote,
            refs,
            buf,
            acyclic,
            last,
            prefix,
            minus,
            side,
            visited,
        };
        state.write_term(sp, a)
    }

    impl<'a, T: Write> State<'a, T> {
        pub(crate) fn write_term(
            &mut self,
            sp: (Option<Specifier>, Priority),
            a0: Addr,
        ) -> fmt::Result {
            let mchn = self.mchn;
            let a = mchn.deref(a0);
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Ref => self.write_ref(a)?,
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    self.write_con(sp, c)?
                }
                cell::Lis => self.write_lis(sp, a)?,
                cell::Str => self.write_str(sp, a)?,
            }
            self.minus = false;
            self.prefix = false;
            self.side = Side::Right;
            Ok(())
        }

        fn write_ref(&mut self, a: Addr) -> fmt::Result {
            let mchn = self.mchn;
            let (_, name) = self.refs.iter().find(|&&(a0, _)| a0 == a).unwrap();
            write!(self.buf, "{}", space(self.last, "_"))?;
            self.last = '_';
            write!(self.buf, "{}", &*P(mchn, name))
        }

        fn write_con(
            &mut self,
            sp: (Option<Specifier>, Priority),
            c: con::Con,
        ) -> fmt::Result {
            let mchn = self.mchn;
            match c.tag() {
                con::Flt => {
                    let flt = unsafe { con::flt::from_raw(c.value()) };
                    let flt = mchn.get_flt(&flt).unwrap();
                    let minus = self.minus && !(flt.to_f64().unwrap() < 0.0);
                    self.minus = false;
                    self.write_open(minus)?;
                    if !minus {
                        if flt.to_f64().unwrap() < 0.0 {
                            write!(self.buf, "{}", space(self.last, "-2.0"))?;
                        } else {
                            write!(self.buf, "{}", space(self.last, "2.0"))?;
                        }
                    }
                    write!(self.buf, "{}", flt)?;
                    self.last = '2';
                    self.write_close(minus)?;
                }
                con::Int => {
                    let int = unsafe { con::int::from_raw(c.value()) };
                    let mut minus = self.minus;
                    self.minus = false;
                    match int.get_tiny() {
                        Some(int) => {
                            minus &= !int.is_negative();
                            self.write_open(minus)?;
                            if int.is_negative() {
                                write!(self.buf, "{}", space(self.last, "-2"))?;
                            } else {
                                write!(self.buf, "{}", space(self.last, "2"))?;
                            }
                            write!(self.buf, "{}", int)?;
                            self.last = if int == 0 { '0' } else { '1' };
                        }
                        None => {
                            let int = mchn.get_int(&int).unwrap();
                            minus &= !int.is_negative();
                            self.write_open(minus)?;
                            if int.is_negative() {
                                write!(self.buf, "{}", space(self.last, "-2"))?;
                            } else {
                                write!(self.buf, "{}", space(self.last, "2"))?;
                            }
                            write!(self.buf, "{}", int)?;
                            self.last = if int.is_zero() { '0' } else { '1' };
                        }
                    }
                    self.write_close(minus)?;
                }
                con::Atom => {
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    let atom = match atom.get_tiny() {
                        Some(atom) => atom,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    let atom = Cow::from(atom);
                    let (atom, quote) = super::squote((atom, self.squote));
                    let brackets =
                        mchn.ops.get(&*atom).is_some() && sp.0.is_some();
                    self.write_open(brackets)?;
                    if !brackets {
                        if quote {
                            write!(self.buf, "{}", space(self.last, "'"))?;
                        } else {
                            write!(self.buf, "{}", space(self.last, &*atom))?;
                        }
                    }
                    if quote {
                        write!(self.buf, "'{}'", atom)?;
                        self.last = '\'';
                    } else {
                        write!(self.buf, "{}", atom)?;
                        if let Some(c) = atom.chars().last() {
                            self.last = c;
                        }
                    }
                    self.write_close(brackets)?;
                }
            }
            Ok(())
        }

        fn write_lis(
            &mut self,
            sp: (Option<Specifier>, Priority),
            a0: Addr,
        ) -> fmt::Result {
            // let ss = |start, size| start..start + size;
            let cmp = super::super::extralogical::cmp;
            let eq = |a0, a1| cmp(self.mchn, a0, a1).is_eq();
            let choice = if !self.acyclic
                && (self.visited.contains_key(&a0)
                    || self.visited.keys().any(|&a| eq(a, a0)))
            {
                // TODO: Investigate this leap of faith.
                self.refs.iter().find(|&&(a, _)| eq(a, a0))
            } else {
                None
            };
            if let Some((_, name)) = choice {
                let name = &*P(self.mchn, name);
                write!(self.buf, "{}", name)?;
                if let Some(c) = name.chars().last() {
                    self.last = c;
                }
            } else {
                let mchn = self.mchn;
                let cell = *mchn.store(a0);
                assert_eq!(cell.tag(), cell::Lis);
                let i = cell.value() as usize;
                let (name, arity) = (Cow::from("."), 2);
                let mut addrs = Vec::new();
                let la;
                {
                    use hashbrown::HashSet;

                    let mut visited = HashSet::new();
                    let mut a = a0;
                    loop {
                        if !self.acyclic {
                            if visited.contains(&a)
                                || visited.iter().any(|&a0| eq(a0, a))
                            {
                                la = a;
                                break;
                            }
                            if self
                                .refs
                                .iter()
                                .find(|&&(a0, _)| eq(a0, a))
                                .is_some()
                            {
                                let _ = visited.insert(a);
                            }
                        }
                        let cell = *mchn.store(a);
                        a = match cell.tag() {
                            cell::Lis => {
                                let i = cell.value() as usize;
                                addrs.push((a, mchn.deref(addr::heap(i))));
                                mchn.deref(addr::heap(i + 1))
                            }
                            _ => {
                                la = a;
                                break;
                            }
                        };
                        if !self.acyclic
                            && (self.visited.contains_key(&a)
                                || self.visited.keys().any(|&a0| eq(a0, a)))
                        {
                            la = a;
                            log::warn!("global visited");
                            break;
                        }
                    }
                }
                *self.visited.entry(a0).or_insert(0) += 1;
                let mut ops = match mchn.ops.get(&*name) {
                    Some(ops) => ops
                        .as_slice()
                        .iter()
                        .filter(|&(s, _)| s.arity() == arity)
                        .cloned()
                        .collect(),
                    None => Vec::new(),
                };
                let dquote = self.dquote
                    && 'dquote: {
                        let cell = *mchn.store(la);
                        let cell::Con = cell.tag() else {
                            break 'dquote false;
                        };
                        let c = unsafe { con::from_raw(cell.value()) };
                        let con::Atom = c.tag() else {
                            break 'dquote false;
                        };
                        let atom =
                            unsafe { cell::con::atom::from_raw(c.value()) };
                        atom.get_tiny() == Some("[]")
                    }
                    && addrs.iter().all(|&(_, a)| {
                        let cell = *mchn.store(a);
                        let cell::Con = cell.tag() else { return false };
                        let c = unsafe { con::from_raw(cell.value()) };
                        let con::Atom = c.tag() else { return false };
                        let atom = unsafe { con::atom::from_raw(c.value()) };
                        let atom = match atom.get_tiny() {
                            Some(atom) => atom,
                            None => &**mchn.get_atom(&atom).unwrap(),
                        };
                        atom.chars().count() == 1
                    });
                if dquote {
                    write!(self.buf, "\"")?;
                    for (_, a) in addrs {
                        let cell = *mchn.store(a);
                        assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let atom = unsafe { con::atom::from_raw(c.value()) };
                        let atom = match atom.get_tiny() {
                            Some(atom) => atom,
                            None => &**mchn.get_atom(&atom).unwrap(),
                        };
                        for c in atom.chars() {
                            match c {
                                '\x07' => write!(self.buf, "\\a")?,
                                '\x08' => write!(self.buf, "\\b")?,
                                '\x0c' => write!(self.buf, "\\f")?,
                                '\r' => write!(self.buf, "\\r")?,
                                '\t' => write!(self.buf, "\\t")?,
                                '\n' => write!(self.buf, "\\n")?,
                                '\x0b' => write!(self.buf, "\\v")?,
                                '"' => write!(self.buf, "\"\"")?,
                                '\\' => write!(self.buf, "\\\\")?,
                                c if !prolog::lexer::prolog_char(c) => {
                                    write!(self.buf, "\\x{:x}\\", c as u32)?;
                                }
                                c => write!(self.buf, "{}", c)?,
                            }
                        }
                    }
                    write!(self.buf, "\"")?;
                    self.last = '"';
                } else if let Some((s, p)) = ops.pop() {
                    let dot = con::Atom::try_from(".").unwrap();
                    self.write_operator(sp, s, p, (dot, 2), i)?;
                } else {
                    let sp = (None, Priority::try_from(999).unwrap());
                    let cell = *mchn.store(la);
                    write!(self.buf, "[")?;
                    self.last = '[';
                    let mut iter = addrs.iter().copied();
                    {
                        let (a, a0) = iter.next().unwrap();
                        *self.visited.entry(a).or_insert(0) += 1;
                        self.write_term(sp, a0)?;
                    }
                    for (a, a0) in iter {
                        *self.visited.entry(a).or_insert(0) += 1;
                        write!(self.buf, ",")?;
                        self.last = ',';
                        self.write_term(sp, a0)?;
                    }
                    let not_nil = 'tail: {
                        let cell::Con = cell.tag() else { break 'tail true };
                        let c = unsafe { cell::con::from_raw(cell.value()) };
                        let cell::con::Atom = c.tag() else { break 'tail true };
                        let atom =
                            unsafe { cell::con::atom::from_raw(c.value()) };
                        atom.get_tiny() != Some("[]")
                    };
                    if not_nil {
                        write!(self.buf, "|")?;
                        self.last = '|';
                        self.write_term(sp, la)?;
                    }
                    for (a, _) in addrs {
                        let n = self.visited.get_mut(&a).unwrap();
                        *n -= 1;
                        if *n == 0 {
                            self.visited.remove(&a);
                        }
                    }
                    write!(self.buf, "]")?;
                    self.last = ']';
                }
                let n = self.visited.get_mut(&a0).unwrap();
                *n -= 1;
                if *n == 0 {
                    self.visited.remove(&a0);
                }
            }
            Ok(())
        }

        fn write_str(
            &mut self,
            sp: (Option<Specifier>, Priority),
            a0: Addr,
        ) -> fmt::Result {
            let ss = |start, size| start..start + size;
            let cmp = super::super::extralogical::cmp;
            let eq = |a0, a1| cmp(self.mchn, a0, a1).is_eq();
            let choice = if !self.acyclic
                && (self.visited.contains_key(&a0)
                    || self.visited.keys().any(|&a| eq(a, a0)))
            {
                // TODO: Investigate this leap of faith.
                self.refs.iter().find(|&&(a, _)| eq(a, a0))
            } else {
                None
            };
            if let Some((_, name)) = choice {
                let name = &*P(self.mchn, name);
                write!(self.buf, "{}", name)?;
                if let Some(c) = name.chars().last() {
                    self.last = c;
                }
            } else {
                let mchn = self.mchn;
                *self.visited.entry(a0).or_insert(0) += 1;
                let cell = *mchn.store(a0);
                assert_eq!(cell.tag(), cell::Str);
                let i = cell.value() as usize;
                let cell = mchn.heap[i];
                assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                let (name, arity) = (pi.name(), *pi.arity() as usize);
                let ops = if arity > 0 && arity < 3 {
                    match mchn.ops.get(&*P(mchn, &name)) {
                        Some(ops) => ops
                            .as_slice()
                            .iter()
                            .filter(|&(s, _)| s.arity() == arity)
                            .cloned()
                            .collect(),
                        None => Vec::new(),
                    }
                } else {
                    Vec::new()
                };
                if let Some(&(s, p)) = ops.first() {
                    self.write_operator(sp, s, p, (name, arity), i + 1)?;
                } else if &*P(mchn, &name) == "{}" && arity == 1 {
                    let a = addr::heap(i + 1);
                    let sp = (None, Priority::try_from(1200).unwrap());
                    write!(self.buf, "{{")?;
                    self.last = '{';
                    self.write_term(sp, a)?;
                    write!(self.buf, "}}")?;
                    self.last = '}';
                } else {
                    self.write_name(name)?;
                    self.write_open(true)?;
                    let sp = (None, Priority::try_from(999).unwrap());
                    let mut iter = ss(i + 1, arity).map(addr::heap);
                    {
                        let a = iter.next().unwrap();
                        self.write_term(sp, a)?;
                    }
                    for a in iter {
                        write!(self.buf, ",")?;
                        self.last = ',';
                        self.write_term(sp, a)?;
                    }
                    self.write_close(true)?;
                }
                let n = self.visited.get_mut(&a0).unwrap();
                *n -= 1;
                if *n == 0 {
                    self.visited.remove(&a0);
                }
            }
            Ok(())
        }

        fn write_operator(
            &mut self,
            sp: (Option<Specifier>, Priority),
            s: Specifier,
            p: Priority,
            (name, arity): (con::Atom, usize),
            i: usize,
        ) -> fmt::Result {
            debug_assert_eq!(s.arity(), arity);
            self.write_open(p > sp.1)?;
            match s {
                Specifier::XFX => {
                    let brackets = self.prefix && self.minus;
                    self.write_open(brackets)?;
                    {
                        let sp = (Some(s), p - 1);
                        let a = addr::heap(i + 0);
                        self.side = Side::Left;
                        self.write_term(sp, a)?;
                    }
                    debug_assert!(!self.prefix);
                    if let Some("|") = name.get_tiny() {
                        write!(self.buf, "|")?;
                        self.last = '|';
                    } else
                    //
                    {
                        self.write_name(name)?;
                    }
                    {
                        let sp = (Some(s), p - 1);
                        let a = addr::heap(i + 1);
                        self.side = Side::Right;
                        self.write_term(sp, a)?;
                    }
                    self.write_close(brackets)?;
                }
                Specifier::XFY => {
                    let brackets = false
                        || (p == sp.1
                            && self.side == Side::Left
                            && match sp.0 {
                                Some(Specifier::YFX | Specifier::YF) => true,
                                _ => false,
                            })
                        || (self.prefix && self.minus);
                    self.write_open(brackets)?;
                    {
                        let sp = (Some(s), p - 1);
                        let a = addr::heap(i + 0);
                        self.side = Side::Left;
                        self.write_term(sp, a)?;
                    }
                    debug_assert!(!self.prefix);
                    if let Some("|") = name.get_tiny() {
                        write!(self.buf, "|")?;
                        self.last = '|';
                    } else
                    //
                    {
                        if let Some(",") = name.get_tiny() {
                            write!(self.buf, ",")?;
                            self.last = ',';
                        } else {
                            self.write_name(name)?;
                        }
                    }
                    {
                        let sp = (Some(s), p);
                        let a = addr::heap(i + 1);
                        self.side = Side::Right;
                        self.write_term(sp, a)?;
                    }
                    self.write_close(brackets)?;
                }
                Specifier::YFX => {
                    let brackets = self.prefix && self.minus;
                    self.write_open(brackets)?;
                    {
                        let sp = (Some(s), p);
                        let a = addr::heap(i + 0);
                        self.side = Side::Left;
                        self.write_term(sp, a)?;
                    }
                    debug_assert!(!self.prefix);
                    if let Some("|") = name.get_tiny() {
                        write!(self.buf, "|")?;
                        self.last = '|';
                    } else
                    //
                    {
                        self.write_name(name)?;
                    }
                    {
                        let sp = (Some(s), p - 1);
                        let a = addr::heap(i + 1);
                        self.side = Side::Right;
                        self.write_term(sp, a)?;
                    }
                    self.write_close(brackets)?;
                }
                Specifier::FX => {
                    self.write_name(name)?;
                    self.prefix = true;
                    self.minus = name.get_tiny() == Some("-");
                    {
                        let sp = (Some(s), p - 1);
                        let a = addr::heap(i + 0);
                        self.side = Side::Right;
                        self.write_term(sp, a)?;
                    }
                    self.minus = false;
                    self.prefix = false;
                }
                Specifier::FY => {
                    let brackets = p == sp.1
                        && self.side == Side::Left
                        && match sp.0 {
                            Some(Specifier::YFX | Specifier::YF) => true,
                            _ => false,
                        };
                    self.write_open(brackets)?;
                    self.write_name(name)?;
                    self.prefix = true;
                    self.minus = name.get_tiny() == Some("-");
                    {
                        let sp = (Some(s), p);
                        let a = addr::heap(i + 0);
                        self.side = Side::Right;
                        self.write_term(sp, a)?;
                    }
                    self.minus = false;
                    self.prefix = false;
                    self.write_close(brackets)?;
                }
                Specifier::XF => {
                    {
                        let sp = (Some(s), p - 1);
                        let a = addr::heap(i + 0);
                        self.side = Side::Left;
                        self.write_term(sp, a)?;
                    }
                    self.write_name(name)?;
                }
                Specifier::YF => {
                    {
                        let sp = (Some(s), p);
                        let a = addr::heap(i + 0);
                        self.side = Side::Left;
                        self.write_term(sp, a)?;
                    }
                    self.write_name(name)?;
                }
            }
            self.write_close(p > sp.1)?;
            Ok(())
        }

        fn write_open(&mut self, write: bool) -> fmt::Result {
            if write {
                if self.prefix {
                    self.prefix = false;
                    write!(self.buf, " (")?;
                } else {
                    write!(self.buf, "(")?;
                }
                self.last = '(';
                self.minus = false;
            }
            Ok(())
        }

        fn write_close(&mut self, write: bool) -> fmt::Result {
            if write {
                write!(self.buf, ")")?;
                self.last = ')';
            }
            Ok(())
        }

        fn write_name(&mut self, name: con::Atom) -> fmt::Result {
            let name = &*P(self.mchn, &name);
            let name = Cow::from(name);
            let (name, quote) = super::squote((name, self.squote));
            if quote {
                write!(self.buf, "{}", space(self.last, "'"))?;
                write!(self.buf, "'{}'", name)?;
                self.last = '\'';
            } else {
                write!(self.buf, "{}", space(self.last, &*name))?;
                write!(self.buf, "{}", name)?;
                if let Some(c) = name.chars().last() {
                    self.last = c;
                }
            }
            self.minus = false;
            self.prefix = false;
            Ok(())
        }
    }

    fn space<'a>(a0: char, b: &str) -> &'a str {
        if let Some(b0) = b.chars().next() {
            if false
                || (prolog::lexer::alphanumeric_char(a0)
                    && prolog::lexer::alphanumeric_char(b0))
                || (prolog::lexer::graphic_token_char(a0)
                    && prolog::lexer::graphic_token_char(b0))
                || (prolog::lexer::single_quote_char(a0)
                    && prolog::lexer::single_quote_char(b0))
                || (a0 == '0' && prolog::lexer::single_quote_char(b0))
                || (prolog::lexer::decimal_digit_char(a0)
                    && (b == "." || b == "e"))
            {
                " "
            } else {
                ""
            }
        } else {
            ""
        }
    }
}

fn squote<'a>((name, quote): (Cow<'a, str>, bool)) -> (Cow<'a, str>, bool) {
    use core::fmt::Write;

    if !quote {
        (name, quote)
    } else if name.chars().any(|c| {
        !prolog::lexer::prolog_char(c)
            || prolog::lexer::horizontal_tab_char(c)
            || prolog::lexer::new_line_char(c)
            || prolog::lexer::single_quote_char(c)
    }) {
        let mut s = String::new();
        for c in name.chars() {
            match c {
                '\x07' => s.push_str("\\a"),
                '\x08' => s.push_str("\\b"),
                '\x0c' => s.push_str("\\f"),
                '\r' => s.push_str("\\r"),
                '\t' => s.push_str("\\t"),
                '\n' => s.push_str("\\n"),
                '\x0b' => s.push_str("\\v"),
                c if !prolog::lexer::prolog_char(c) => {
                    let _ = write!(s, "\\x{:x}\\", c as u32);
                }
                '\'' => s.push_str("''"),
                '\\' => s.push_str("\\\\"),
                c => s.push(c),
            }
        }
        (Cow::from(s), true)
    } else if name.chars().any(prolog::lexer::backslash_char)
        && !name.chars().all(prolog::lexer::graphic_token_char)
    {
        let mut s = String::new();
        for c in name.chars() {
            match c {
                '\\' => s.push_str("\\\\"),
                c => s.push(c),
            }
        }
        (Cow::from(s), true)
    } else if &*name == "[]" || &*name == "{}" || &*name == "!" || &*name == ";"
    {
        (name, false)
    } else if let Some(c) = name.chars().next() {
        let quote = false
            || prolog::lexer::capital_letter_char(c)
            || prolog::lexer::underscore_char(c)
            || prolog::lexer::decimal_digit_char(c)
            || &*name == "."
            || name.chars().any(prolog::lexer::space_char)
            || name.chars().any(prolog::lexer::solo_char)
            // || name.chars().any(prolog::lexer::meta_char)
            || name.chars().any(prolog::lexer::double_quote_char)
            || name.chars().any(prolog::lexer::back_quote_char)
            || name.starts_with("/*")
            || (name.chars().any(prolog::lexer::alphanumeric_char)
                && name.chars().any(prolog::lexer::graphic_char));
        (name, quote)
    } else {
        // Empty atom.
        (name, true)
    }
}

pub(super) fn to_chars(mchn: &mut Machine) -> Option<Pa> {
    use core::iter;
    use core::str::FromStr;

    let pi = ("$term_to_chars", 8);
    let resource_err = |mchn: &mut Machine, resource: &str| -> Option<Pa> {
        let resource = mchn.mk_atom(resource).unwrap();
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let addrs_from = |mchn: &mut Machine, a0: Addr| -> (Vec<Addr>, Addr) {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    mchn.deref(addr::heap(i + 1))
                }
                _ => break,
            }
        }
        (addrs, a)
    };
    let a0 = mchn.deref(addr::reg(0)); // term
    let a1 = mchn.deref(addr::reg(1)); // variable_names
    let a2 = mchn.deref(addr::reg(2)); // cycle_names
    let a3 = mchn.deref(addr::reg(3)); // squote
    let a4 = mchn.deref(addr::reg(4)); // dquote
    let a5 = mchn.deref(addr::reg(5)); // ops
    let a6 = mchn.deref(addr::reg(6)); // Cs0
    let a7 = mchn.deref(addr::reg(7)); // Cs
    let refs: Vec<_> = {
        let equal = con::Atom::try_from("=").unwrap();
        iter::empty()
            .chain(addrs_from(mchn, a1).0)
            .chain(addrs_from(mchn, a2).0)
            .map(|a| {
                let cell = *mchn.store(a);
                assert_eq!(cell.tag(), cell::Str);
                let i = cell.value() as usize;
                let cell = mchn.heap[i];
                debug_assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                assert!((pi.name(), *pi.arity()) == (equal, 2));
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                debug_assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let atom = unsafe { con::atom::from_raw(c.value()) };
                let addr = mchn.deref(addr::heap(i + 2));
                (addr, atom)
            })
            .collect()
    };
    let squote = {
        let cell = *mchn.store(a3);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let dquote = {
        let cell = *mchn.store(a4);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let ops = {
        let cell = *mchn.store(a5);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let mut buffer = String::new();
    if !ops {
        canonically::write(&mut buffer, mchn, squote, &refs, a0).unwrap();
    } else {
        operationally::write(&mut buffer, mchn, squote, dquote, &refs, a0)
            .unwrap();
    }
    let str = &*buffer;
    let cell = *mchn.store(a7);
    let mut list = match cell.tag() {
        cell::Ref if !str.is_empty() => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Stack => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    mchn.heap.push(cell);
                    mchn.h += 1;
                    mchn.bind(a7, a);
                    cell
                }
                _ => cell,
            }
        }
        _ => cell,
    };
    let mut buffer = [0; 4];
    #[cfg(feature = "cell32")]
    {
        let reserve = 4 * mchn.regs.len();
        let limit = addr::MAX as usize - reserve;
        if mchn.h + 2 * str.chars().count() >= limit {
            return resource_err(mchn, "memory");
        }
    }
    let reserve = mchn.regs.len() + 2 * str.chars().count();
    if mchn.heap.try_reserve(reserve).is_err() {
        return resource_err(mchn, "memory");
    }
    for c in str.chars().rev() {
        let h = mchn.h;
        let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
        let c = cell::con::from_atom(name);
        let cell = cell::from_con(c);
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[8] = list;
    mchn.unify(a6, addr::reg(8));
    None
}

pub(super) fn lt(mchn: &mut Machine) -> Option<Pa> {
    match cmp(mchn, addr::reg(0), addr::reg(1)) {
        (_, None) => {
            let name = mchn.mk_atom("@<").unwrap();
            let arity = Arity::try_from(2).unwrap();
            let pi = Pi::from((name, arity));
            let cell = mchn.instantiation_error(pi);
            Some(mchn.throw(cell))
        }
        (_, Some(ordering)) => {
            mchn.fail = !(ordering == Ordering::Less);
            None
        }
    }
}

pub(super) fn le(mchn: &mut Machine) -> Option<Pa> {
    match cmp(mchn, addr::reg(0), addr::reg(1)) {
        (_, None) => {
            let name = mchn.mk_atom("@=<").unwrap();
            let arity = Arity::try_from(2).unwrap();
            let pi = Pi::from((name, arity));
            let cell = mchn.instantiation_error(pi);
            Some(mchn.throw(cell))
        }
        (_, Some(ordering)) => {
            mchn.fail = !(ordering != Ordering::Greater);
            None
        }
    }
}

pub(super) fn eq(mchn: &mut Machine) -> Option<Pa> {
    match cmp(mchn, addr::reg(0), addr::reg(1)) {
        (None, _) => {
            let name = mchn.mk_atom("@=").unwrap();
            let arity = Arity::try_from(2).unwrap();
            let pi = Pi::from((name, arity));
            let cell = mchn.instantiation_error(pi);
            Some(mchn.throw(cell))
        }
        (Some(equal), _) => {
            mchn.fail = !equal;
            None
        }
    }
}

pub(super) fn ge(mchn: &mut Machine) -> Option<Pa> {
    match cmp(mchn, addr::reg(0), addr::reg(1)) {
        (_, None) => {
            let name = mchn.mk_atom("@>=").unwrap();
            let arity = Arity::try_from(2).unwrap();
            let pi = Pi::from((name, arity));
            let cell = mchn.instantiation_error(pi);
            Some(mchn.throw(cell))
        }
        (_, Some(ordering)) => {
            mchn.fail = !(ordering != Ordering::Less);
            None
        }
    }
}

pub(super) fn gt(mchn: &mut Machine) -> Option<Pa> {
    match cmp(mchn, addr::reg(0), addr::reg(1)) {
        (_, None) => {
            let name = mchn.mk_atom("@>").unwrap();
            let arity = Arity::try_from(2).unwrap();
            let pi = Pi::from((name, arity));
            let cell = mchn.instantiation_error(pi);
            Some(mchn.throw(cell))
        }
        (_, Some(ordering)) => {
            mchn.fail = !(ordering == Ordering::Greater);
            None
        }
    }
}

pub(super) fn ne(mchn: &mut Machine) -> Option<Pa> {
    match cmp(mchn, addr::reg(0), addr::reg(1)) {
        (None, _) => {
            let name = mchn.mk_atom("@\\=").unwrap();
            let arity = Arity::try_from(2).unwrap();
            let pi = Pi::from((name, arity));
            let cell = mchn.instantiation_error(pi);
            Some(mchn.throw(cell))
        }
        (Some(equal), _) => {
            mchn.fail = equal;
            None
        }
    }
}

pub(super) fn compare(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$term_compare", 5);
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let (_, Some(ordering)) = cmp(mchn, a1, a2) else {
        return instantiation_err(mchn);
    };
    let (ordering, min, max) = match ordering {
        Ordering::Less => ("<", a1, a2),
        Ordering::Equal => ("=", a1, a2),
        Ordering::Greater => (">", a2, a1),
    };
    let name = con::Atom::try_from(ordering).unwrap();
    let c = con::from_atom(name);
    let data = [
        (addr::reg(0), cell::from_con(c)),
        (addr::reg(3), *mchn.store(min)),
        (addr::reg(4), *mchn.store(max)),
    ];
    for (addr, cell) in data.into_iter() {
        mchn.regs[5] = cell;
        mchn.unify(addr, addr::reg(5));
        if mchn.fail {
            break;
        }
    }
    None
}

// Reset.
pub(super) fn rst0(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$term_rst0", 3);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let resource_err = |mchn: &mut Machine, resource: &str| -> Option<Pa> {
        let resource = mchn.mk_atom(resource).unwrap();
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref | cell::Lis | cell::Str) => {
            instantiation_err(mchn)
        }
        (_, cell::Con) | (cell::Lis | cell::Str, _) => fail(mchn),
        // (cell::Con, cell::Ref) => {
        //     let c0 = unsafe { con::from_raw(cell0.value()) };
        //     if c0.tag() != con::Int {
        //         return fail(mchn);
        //     }
        //     let int = unsafe { con::int::from_raw(c0.value()) };
        //     let Some(int) = int.get_tiny() else { return fail(mchn) };
        //     if !(int >= 0 && int < arity::MAX as con::int::tiny::Int) {
        //         return fail(mchn);
        //     }
        //     instantiation_err(mchn)
        // }
        (cell::Con, cell::Ref | cell::Lis | cell::Str) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            if c0.tag() != con::Int {
                return fail(mchn);
            }
            let int = unsafe { con::int::from_raw(c0.value()) };
            let Some(int) = int.get_tiny() else { return fail(mchn) };
            if !(int >= 0 && int < arity::MAX as con::int::tiny::Int) {
                return fail(mchn);
            }
            let n = int as usize;
            let cell = match cell1.tag() {
                cell::Ref => return instantiation_err(mchn),
                cell::Lis => {
                    let i = cell1.value() as usize;
                    let arity = 2;
                    if n >= arity {
                        return fail(mchn);
                    }
                    #[cfg(feature = "cell32")]
                    {
                        let reserve = 4 * mchn.regs.len();
                        let limit = addr::MAX as usize - reserve;
                        if mchn.h + arity >= limit {
                            return resource_err(mchn, "memory");
                        }
                    }
                    let reserve = mchn.regs.len() + arity;
                    if mchn.heap.try_reserve(reserve).is_err() {
                        return resource_err(mchn, "memory");
                    }
                    let h = mchn.h;
                    let cell = cell::from_lis(h);
                    mchn.heap.extend_from_within(i..i + arity);
                    mchn.h += arity;
                    let a = addr::heap(h + n);
                    mchn.heap[h + n] = cell::from_ref(a);
                    cell
                }
                cell::Str => {
                    let i = cell1.value() as usize;
                    let cell = mchn.heap[i];
                    debug_assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { con::from_raw(cell.value()) };
                    debug_assert_eq!(c.tag(), con::Atom);
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    let arity = *pi.arity() as usize;
                    if n >= arity {
                        return fail(mchn);
                    }
                    #[cfg(feature = "cell32")]
                    {
                        let reserve = 4 * mchn.regs.len();
                        let limit = addr::MAX as usize - reserve;
                        if mchn.h + 2 + arity >= limit {
                            return resource_err(mchn, "memory");
                        }
                    }
                    let reserve = mchn.regs.len() + 2 + arity;
                    if mchn.heap.try_reserve(reserve).is_err() {
                        return resource_err(mchn, "memory");
                    }
                    let h = mchn.h;
                    let cell = cell::from_str(h + 1);
                    mchn.heap.push(cell);
                    mchn.heap.extend_from_within(i..i + 1 + arity);
                    mchn.h += 2 + arity;
                    let a = addr::heap(h + 2 + n);
                    mchn.heap[h + 2 + n] = cell::from_ref(a);
                    cell
                }
                _ => unreachable!(),
            };
            mchn.regs[3] = cell;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
    }
}

pub(super) fn arg0(mchn: &mut Machine) -> Option<Pa> {
    use crate::debug::P;

    let pi = ("$term_arg0", 4);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let a3 = mchn.deref(addr::reg(3));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    'first: {
        if let cell::Ref = cell0.tag() {
            break 'first;
        }
        let cell::Con = cell0.tag() else { return fail(mchn) };
        let c0 = unsafe { con::from_raw(cell0.value()) };
        let con::Atom = c0.tag() else { return fail(mchn) };
        let atom0 = unsafe { con::atom::from_raw(c0.value()) };
        match &*P(&*mchn, &atom0) {
            "put" | "get" => (),
            _ => return fail(mchn),
        }
    }
    match (cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref | cell::Lis | cell::Str) => {
            instantiation_err(mchn)
        }
        (_, cell::Con) | (cell::Lis | cell::Str, _) => fail(mchn),
        // (cell::Con, cell::Ref) => {
        //     let c1 = unsafe { con::from_raw(cell1.value()) };
        //     if c1.tag() != con::Int {
        //         return fail(mchn);
        //     }
        //     let int = unsafe { con::int::from_raw(c1.value()) };
        //     let Some(int) = int.get_tiny() else { return fail(mchn) };
        //     if !(int >= 0 && int < arity::MAX as con::int::tiny::Int) {
        //         return fail(mchn);
        //     }
        //     instantiation_err(mchn)
        // }
        (cell::Con, cell::Ref | cell::Lis | cell::Str) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            if c1.tag() != con::Int {
                return fail(mchn);
            }
            let int = unsafe { con::int::from_raw(c1.value()) };
            let Some(int) = int.get_tiny() else { return fail(mchn) };
            if !(int >= 0 && int < arity::MAX as con::int::tiny::Int) {
                return fail(mchn);
            }
            let n = int as usize;
            let i = match cell2.tag() {
                cell::Ref => return instantiation_err(mchn),
                cell::Lis => {
                    let i = cell2.value() as usize;
                    let arity = 2;
                    if n >= arity {
                        return fail(mchn);
                    }
                    i + n
                }
                cell::Str => {
                    let i = cell2.value() as usize;
                    let cell = mchn.heap[i];
                    debug_assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { con::from_raw(cell.value()) };
                    debug_assert_eq!(c.tag(), con::Atom);
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    let arity = *pi.arity() as usize;
                    if n >= arity {
                        return fail(mchn);
                    }
                    i + 1 + n
                }
                _ => unreachable!(),
            };
            assert_eq!(cell0.tag(), cell::Con);
            let c0 = unsafe { con::from_raw(cell0.value()) };
            assert_eq!(c0.tag(), con::Atom);
            let atom0 = unsafe { con::atom::from_raw(c0.value()) };
            match &*P(&*mchn, &atom0) {
                "put" => {
                    let cell = *mchn.store(a3);
                    match cell.tag() {
                        cell::Ref => {
                            let cell = match a3.tag() {
                                addr::Reg => unreachable!(),
                                addr::Heap => cell,
                                addr::Stack => {
                                    let h = mchn.h;
                                    let cell = cell::from_ref(addr::heap(h));
                                    mchn.heap.push(cell);
                                    mchn.h += 1;
                                    mchn.unify(a3, addr::heap(h));
                                    cell
                                }
                            };
                            mchn.heap[i] = cell
                        }
                        _ => mchn.heap[i] = cell,
                    }
                }
                "get" => mchn.unify(a3, addr::heap(i)),
                _ => unreachable!(),
            }
            None
        }
    }
}

pub(super) fn functor(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$term_functor", 3);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let resource_err = |mchn: &mut Machine, resource: &str| -> Option<Pa> {
        let resource = mchn.mk_atom(resource).unwrap();
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let representation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let flag = mchn.mk_atom("max_arity").unwrap();
        let cell = mchn.representation_error(flag, pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let cell = *mchn.store(a0);
    let (name, arity) = match cell.tag() {
        cell::Ref => {
            let cell1 = *mchn.store(a1);
            let cell2 = *mchn.store(a2);
            return match (cell1.tag(), cell2.tag()) {
                (cell::Ref | cell::Con, cell::Ref) => instantiation_err(mchn),
                // (cell::Ref, cell::Con) => {
                //     let c2 = unsafe { con::from_raw(cell2.value()) };
                //     if c2.tag() != con::Int {
                //         return fail(mchn);
                //     }
                //     instantiation_err(mchn)
                // }
                (cell::Ref | cell::Con, cell::Con) => {
                    let c2 = unsafe { con::from_raw(cell2.value()) };
                    if c2.tag() != con::Int {
                        return fail(mchn);
                    }
                    let int2 = unsafe { con::int::from_raw(c2.value()) };
                    let arity = match int2.get_tiny() {
                        Some(i2) => {
                            if i2 < 0 {
                                return fail(mchn);
                            }
                            if i2 > arity::MAX as _ {
                                return representation_err(mchn);
                            }
                            i2 as usize
                        }
                        None => {
                            let i2 = mchn.get_int(&int2).unwrap();
                            return if i2.is_negative() {
                                fail(mchn)
                            } else {
                                representation_err(mchn)
                            };
                        }
                    };
                    let arity = Arity::try_from(arity).unwrap();
                    if cell1.tag() == cell::Ref {
                        return instantiation_err(mchn);
                    }
                    if *arity == 0 {
                        mchn.unify(a0, a1)
                    } else {
                        let c1 = unsafe { con::from_raw(cell1.value()) };
                        let con::Atom = c1.tag() else { return fail(mchn) };
                        #[cfg(feature = "cell32")]
                        {
                            let reserve = 4 * mchn.regs.len();
                            let limit = addr::MAX as usize - reserve;
                            if mchn.h + 2 + *arity as usize >= limit {
                                return resource_err(mchn, "memory");
                            }
                        }
                        let reserve = mchn.regs.len() + 2 + *arity as usize;
                        if mchn.heap.try_reserve(reserve).is_err() {
                            return resource_err(mchn, "memory");
                        }
                        let c1 = unsafe { con::from_raw(cell1.value()) };
                        let name = unsafe { con::atom::from_raw(c1.value()) };
                        let dot = con::Atom::try_from(".").unwrap();
                        let cell = if (name, *arity) == (dot, 2) {
                            let arity = *arity as usize;
                            let h = mchn.h;
                            mchn.heap
                                .extend((0..arity).map(|i| {
                                    cell::from_ref(addr::heap(h + i))
                                }));
                            mchn.h += arity;
                            cell::from_lis(h)
                        } else {
                            let pi = Pi::from((name, arity));
                            let arity = *arity as usize;
                            let h = mchn.h;
                            let cell = cell::from_str(h + 1);
                            mchn.heap
                                .extend_from_slice(&[cell, cell::from_pi(pi)]);
                            mchn.h += 2;
                            let h = mchn.h;
                            mchn.heap
                                .extend((0..arity).map(|i| {
                                    cell::from_ref(addr::heap(h + i))
                                }));
                            mchn.h += arity;
                            cell
                        };
                        mchn.regs[3] = cell;
                        mchn.unify(a0, addr::reg(3));
                    }
                    None
                }
                (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
                    fail(mchn)
                }
            };
        }
        cell::Con => {
            let name = cell;
            let arity = {
                let c = con::from_int(con::Int::try_from(0).unwrap());
                cell::from_con(c)
            };
            (name, arity)
        }
        cell::Lis => {
            let arity = 2;
            let name = {
                let c = con::from_atom(con::Atom::try_from(".").unwrap());
                cell::from_con(c)
            };
            let arity = {
                let c = con::from_int(con::Int::try_from(arity).unwrap());
                cell::from_con(c)
            };
            (name, arity)
        }
        cell::Str => {
            let i = cell.value() as usize;
            let cell = mchn.heap[i];
            debug_assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            debug_assert_eq!(c.tag(), con::Atom);
            let pi = unsafe { con::pi::from_raw(c.value()) };
            let arity = *pi.arity() as isize;
            let name = {
                let c = con::from_atom(pi.name());
                cell::from_con(c)
            };
            let arity = {
                let c = con::from_int(con::Int::try_from(arity).unwrap());
                cell::from_con(c)
            };
            (name, arity)
        }
    };
    for (a, cell) in [(a1, name), (a2, arity)].into_iter() {
        mchn.regs[3] = cell;
        mchn.unify(a, addr::reg(3));
        if mchn.fail {
            break;
        }
    }
    None
}

pub(super) fn univ(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$term_univ", 3);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let resource_err = |mchn: &mut Machine, resource: &str| -> Option<Pa> {
        let resource = mchn.mk_atom(resource).unwrap();
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let ss = |start, size| start..start + size;
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = mchn.store(a0);
    let cell1 = mchn.store(a1);
    // let cell2 = mchn.store(a2);
    let len = |mchn: &Machine, a: Addr| -> (usize, Addr) {
        let mut len = 0;
        let mut a = mchn.deref(a);
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Lis => {
                    let i = cell.value() as usize;
                    len += 1;
                    mchn.deref(addr::heap(i + 1))
                }
                _ => break,
            }
        }
        (len, a)
    };
    match cell1.tag() {
        cell::Ref | cell::Con => (),
        cell::Lis | cell::Str => return fail(mchn),
    }
    let (n, tail) = len(mchn, a2);
    let cell3 = *mchn.store(tail);
    match cell3.tag() {
        cell::Ref => (),
        cell::Con => {
            let c = unsafe { con::from_raw(cell3.value()) };
            let con::Atom = c.tag() else { return fail(mchn) };
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let Some("[]") = atom.get_tiny() else { return fail(mchn) };
        }
        cell::Lis | cell::Str => return fail(mchn),
    }
    let nil = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    match cell0.tag() {
        cell::Ref => {
            if cell1.tag() == cell::Ref || cell3.tag() == cell::Ref {
                return instantiation_err(mchn);
            }
            let arity = n;
            let c1 = unsafe { con::from_raw(cell1.value()) };
            match (arity, c1.tag()) {
                (0, _) => {
                    mchn.unify(a0, a1);
                }
                (_, con::Atom) => {
                    if arity > arity::MAX as usize {
                        let pi = match mchn.code_pi(mchn.p) {
                            Some(pi) => pi,
                            None => {
                                let name = mchn.mk_atom(pi.0).unwrap();
                                let arity = Arity::try_from(pi.1).unwrap();
                                Pi::from((name, arity))
                            }
                        };
                        let flag = mchn.mk_atom("max_arity").unwrap();
                        let cell = mchn.representation_error(flag, pi);
                        return Some(mchn.throw(cell));
                    }
                    #[cfg(feature = "cell32")]
                    {
                        let reserve = 4 * mchn.regs.len();
                        let limit = addr::MAX as usize - reserve;
                        if mchn.h + 2 + arity >= limit {
                            return resource_err(mchn, "memory");
                        }
                    }
                    let reserve = mchn.regs.len() + 2 + arity;
                    if mchn.heap.try_reserve(reserve).is_err() {
                        return resource_err(mchn, "memory");
                    }
                    let dot = con::atom::Atom::try_from(".").unwrap();
                    let name = unsafe { con::atom::from_raw(c1.value()) };
                    let arity = Arity::try_from(arity).unwrap();
                    let h = mchn.h;
                    let cell = if (name, *arity) == (dot, 2) {
                        cell::from_lis(h)
                    } else {
                        let pi = Pi::from((name, arity));
                        let cell = cell::from_str(h + 1);
                        mchn.heap.extend_from_slice(&[cell, cell::from_pi(pi)]);
                        mchn.h += 2;
                        cell
                    };
                    let mut a = a2;
                    for _ in 0..*arity {
                        let cell = *mchn.store(a);
                        let cell = match cell.tag() {
                            cell::Lis => {
                                let i = cell.value() as usize;
                                a = mchn.deref(addr::heap(i));
                                let cell = *mchn.store(a);
                                a = mchn.deref(addr::heap(i + 1));
                                cell
                            }
                            _ => unreachable!(),
                        };
                        mchn.heap.push(cell);
                    }
                    mchn.h += *arity as usize;
                    mchn.regs[3] = cell;
                    mchn.unify(a0, addr::reg(3));
                }
                _ => return fail(mchn),
            }
        }
        cell::Con => {
            if n > 0 {
                return fail(mchn);
            }
            mchn.unify(a0, a1);
            if cell3.tag() == cell::Ref {
                mchn.regs[3] = nil;
                mchn.unify(tail, addr::reg(3));
            }
        }
        cell::Lis => {
            let i = cell0.value() as usize;
            let dot = {
                let name = con::Atom::try_from(".").unwrap();
                cell::from_con(con::from_atom(name))
            };
            let arity = 2;
            if n > arity || (n < arity && cell3.tag() == cell::Con) {
                return fail(mchn);
            }
            {
                mchn.regs[3] = dot;
                mchn.unify(a1, addr::reg(3));
                if mchn.fail {
                    return None;
                }
            }
            #[cfg(feature = "cell32")]
            {
                let reserve = 4 * mchn.regs.len();
                let limit = addr::MAX as usize - reserve;
                if mchn.h + 2 * arity >= limit {
                    return resource_err(mchn, "memory");
                }
            }
            let reserve = mchn.regs.len() + 2 * arity;
            if mchn.heap.try_reserve(reserve).is_err() {
                return resource_err(mchn, "memory");
            }
            let mut list = nil;
            for a in ss(i, arity).map(addr::heap).rev() {
                let a = mchn.deref(a);
                let cell = *mchn.store(a);
                let h = mchn.h;
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
            mchn.regs[3] = list;
            mchn.unify(a2, addr::reg(3));
            if mchn.fail {
                return None;
            }
        }
        cell::Str => {
            let i = cell0.value() as usize;
            let cell = mchn.heap[i];
            debug_assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            debug_assert_eq!(c.tag(), con::Atom);
            let pi = unsafe { con::pi::from_raw(c.value()) };
            let name = {
                let c = con::from_atom(pi.name());
                cell::from_con(c)
            };
            let arity = *pi.arity() as usize;
            if n > arity || (n < arity && cell3.tag() == cell::Con) {
                return fail(mchn);
            }
            {
                mchn.regs[3] = name;
                mchn.unify(a1, addr::reg(3));
                if mchn.fail {
                    return None;
                }
            }
            let mut list = nil;
            for a in ss(i + 1, arity).map(addr::heap).rev() {
                let a = mchn.deref(a);
                let cell = *mchn.store(a);
                let h = mchn.h;
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
            mchn.regs[3] = list;
            mchn.unify(a2, addr::reg(3));
            if mchn.fail {
                return None;
            }
        }
    }
    None
}
