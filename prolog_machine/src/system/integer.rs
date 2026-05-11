use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::cmp::Ordering;

use prolog::Int;

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity, Cell};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn chars(mchn: &mut Machine) -> Option<Pa> {
    use prolog::Token;
    use prolog::lexer;

    let pi = ("$integer_chars", 2);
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
    if mchn.is_unbound(a0) {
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
        let (addrs, tail) = addrs_from(a1);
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
        let int = {
            let syntax_err = |mchn: &mut Machine, reason| -> Cell {
                let reason = mchn.mk_atom(reason).unwrap();
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom("$integer_chars").unwrap();
                        let arity = Arity::try_from(2).unwrap();
                        Pi::from((name, arity))
                    }
                };
                mchn.syntax_error(reason, pi)
            };
            let str = &*string;
            match lexer::read_token(str) {
                Ok((Token::Integer(n), "")) => n,
                Ok((Token::Atom(name), str)) if &*name == "-" => {
                    match lexer::read_token(str) {
                        Ok((Token::Integer(n), "")) => -n,
                        Ok(_) => {
                            let cell = syntax_err(mchn, "incomplete_reduction");
                            return Some(mchn.throw(cell));
                        }
                        Err(e) => {
                            let cell = syntax_err(mchn, &*e.to_string());
                            return Some(mchn.throw(cell));
                        }
                    }
                }
                Ok(_) => {
                    let cell = syntax_err(mchn, "incomplete_reduction");
                    return Some(mchn.throw(cell));
                }
                Err(e) => {
                    let cell = syntax_err(mchn, &*e.to_string());
                    return Some(mchn.throw(cell));
                }
            }
        };
        let int = mchn.mk_int(int).unwrap();
        if let con::int::Huge = int.tag() {
            use self::con::int;

            let reserve = 4 * mchn.regs.len();
            let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
            let len = mchn.strgs.ints.len();
            if len >= limit {
                return resource_err(mchn, "integer");
            }
        }
        let c = con::from_int(int);
        let cell = cell::from_con(c);
        mchn.regs[2] = cell;
        mchn.unify(a0, addr::reg(2));
    } else {
        let cell = mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Int);
        let int = unsafe { con::int::from_raw(c.value()) };
        let integer = match int.get_tiny() {
            Some(int) => int.to_string(),
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_string()
            }
        };
        let mut buffer = [0; 4];
        let mut list = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        for c in integer.chars().rev() {
            let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
            let cell = cell::from_con(con::from_atom(name));
            let h = mchn.h;
            mchn.heap.extend_from_slice(&[cell, list]);
            mchn.h += 2;
            list = cell::from_lis(h);
        }
        mchn.regs[2] = list;
        mchn.unify(a1, addr::reg(2));
    }
    None
}

#[allow(unreachable_patterns)]
pub(super) fn add(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_add", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let add = |mchn: &mut Machine, m: con::Int, n: con::Int| -> con::Int {
        match (m.get_tiny(), n.get_tiny()) {
            (Some(m), Some(n)) => match m.checked_add(n) {
                Some(p) => mchn.mk_int(p as isize).unwrap(),
                None => {
                    let m = Int::from(m);
                    let n = Int::from(n);
                    mchn.mk_int(m + n).unwrap()
                }
            },
            (Some(m), None) => {
                let m = Int::from(m);
                let n = mchn.get_int(&n).unwrap();
                mchn.mk_int(m + n).unwrap()
            }
            (None, Some(n)) => {
                let m = mchn.get_int(&m).unwrap();
                let n = Int::from(n);
                mchn.mk_int(m + n).unwrap()
            }
            (None, None) => {
                let m = mchn.get_int(&m).unwrap();
                let n = mchn.get_int(&n).unwrap();
                mchn.mk_int(m + n.clone()).unwrap()
            }
        }
    };
    let sub = |mchn: &mut Machine, m: con::Int, n: con::Int| -> con::Int {
        match (m.get_tiny(), n.get_tiny()) {
            (Some(m), Some(n)) => match m.checked_sub(n) {
                Some(p) => mchn.mk_int(p as isize).unwrap(),
                None => {
                    let m = Int::from(m);
                    let n = Int::from(n);
                    let p = m - n;
                    mchn.mk_int(p).unwrap()
                }
            },
            (Some(m), None) => {
                let m = Int::from(m);
                let n = mchn.get_int(&n).unwrap();
                let p = m - n;
                mchn.mk_int(p).unwrap()
            }
            (None, Some(n)) => {
                let m = mchn.get_int(&m).unwrap();
                let n = Int::from(n);
                let p = m - n;
                mchn.mk_int(p).unwrap()
            }
            (None, None) => {
                let m = mchn.get_int(&m).unwrap();
                let n = mchn.get_int(&n).unwrap();
                let p = m.clone() - n;
                mchn.mk_int(p).unwrap()
            }
        }
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = add(mchn, int0, int1);
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int1 = sub(mchn, int2, int0);
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(a1, addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int0 = sub(mchn, int2, int1);
            if let con::int::Huge = int0.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c0 = con::from_int(int0);
            let cell0 = cell::from_con(c0);
            mchn.regs[3] = cell0;
            mchn.unify(a0, addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _, _)
        | (_, cell::Lis | cell::Str, _)
        | (_, _, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

#[allow(unreachable_patterns)]
pub(super) fn mul(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_mul", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let mul = |mchn: &mut Machine, m: con::Int, n: con::Int| -> con::Int {
        match (m.get_tiny(), n.get_tiny()) {
            (Some(m), Some(n)) => match m.checked_mul(n) {
                Some(p) => mchn.mk_int(p as isize).unwrap(),
                None => {
                    let m = Int::from(m);
                    let n = Int::from(n);
                    mchn.mk_int(m * n).unwrap()
                }
            },
            (Some(m), None) => {
                let m = Int::from(m);
                let n = mchn.get_int(&n).unwrap();
                mchn.mk_int(m * n).unwrap()
            }
            (None, Some(n)) => {
                let m = mchn.get_int(&m).unwrap();
                let n = Int::from(n);
                mchn.mk_int(m * n).unwrap()
            }
            (None, None) => {
                let m = mchn.get_int(&m).unwrap();
                let n = mchn.get_int(&n).unwrap();
                mchn.mk_int(m * n.clone()).unwrap()
            }
        }
    };
    #[rustfmt::skip]
    let div = |
        mchn: &mut Machine,
        m: con::Int,
        n: con::Int
    | -> Option<con::Int> {
        if n.get_tiny() == Some(0) {
            return None;
        }
        if m.get_tiny() == Some(0) {
            return Some(m);
        }
        let q = match (m.get_tiny(), n.get_tiny()) {
            (Some(m), Some(n)) => match (m.checked_div(n), m.checked_rem(n)) {
                (Some(q), Some(r)) => {
                    if r != 0 {
                        return None;
                    }
                    mchn.mk_int(q as isize).unwrap()
                }
                _ => {
                    let m = Int::from(m);
                    let n = Int::from(n);
                    let (q, r) = m.div_rem(&n);
                    if !r.is_zero() {
                        return None;
                    }
                    mchn.mk_int(q).unwrap()
                }
            },
            (Some(m), None) => {
                let m = Int::from(m);
                let n = mchn.get_int(&n).unwrap();
                let (q, r) = m.div_rem(n);
                if !r.is_zero() {
                    return None;
                }
                mchn.mk_int(q).unwrap()
            }
            (None, Some(n)) => {
                let m = mchn.get_int(&m).unwrap();
                let n = Int::from(n);
                let (q, r) = m.div_rem(&n);
                if !r.is_zero() {
                    return None;
                }
                mchn.mk_int(q).unwrap()
            }
            (None, None) => {
                let m = mchn.get_int(&m).unwrap();
                let n = mchn.get_int(&n).unwrap();
                let (q, r) = m.div_rem(n);
                if !r.is_zero() {
                    return None;
                }
                mchn.mk_int(q).unwrap()
            }
        };
        Some(q)
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = mul(mchn, int0, int1);
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int1 = match div(mchn, int2, int0) {
                Some(int1) => int1,
                None => return fail(mchn),
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(a1, addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int0 = match div(mchn, int2, int1) {
                Some(int0) => int0,
                None => return fail(mchn),
            };
            if let con::int::Huge = int0.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c0 = con::from_int(int0);
            let cell0 = cell::from_con(c0);
            mchn.regs[3] = cell0;
            mchn.unify(a0, addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _, _)
        | (_, cell::Lis | cell::Str, _)
        | (_, _, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn ddqr(mchn: &mut Machine) -> Option<Pa> {
    use crate::debug::P;

    enum Mode {
        Floor, // Toward minus infinity
        Trunc, // Toward number zero
        Ceil,  // Toward plus infinity
    }
    let pi = ("$integer_ddqr", 5);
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
    let a2 = mchn.deref(addr::reg(2));
    let a3 = mchn.deref(addr::reg(3));
    let a4 = mchn.deref(addr::reg(4));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let cell3 = *mchn.store(a3);
    let cell4 = *mchn.store(a4);
    let mode = match cell0.tag() {
        cell::Ref => None,
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let con::Atom = c0.tag() else { return fail(mchn) };
            let atom = unsafe { con::atom::from_raw(c0.value()) };
            let mode = match &*P(&*mchn, &atom) {
                "floor" => Mode::Floor,
                "trunc" => Mode::Trunc,
                "ceil" => Mode::Ceil,
                _ => return fail(mchn),
            };
            Some(mode)
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    for cell in [cell1, cell2, cell3, cell4] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => {
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            if int2.get_tiny() == Some(0) {
                return fail(mchn);
            }
            instantiation_err(mchn)
        }
        (cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            if int2.get_tiny() == Some(0) {
                return fail(mchn);
            }
            let Some(mode) = mode else { return instantiation_err(mchn) };
            let (int3, int4) = match (int1.get_tiny(), int2.get_tiny()) {
                (Some(i1), Some(i2)) => {
                    match (i1.checked_div(i2), i1.checked_rem(i2)) {
                        (Some(mut i3), Some(mut i4)) => {
                            let (i3, i4) = match mode {
                                Mode::Floor => {
                                    if (i2 < 0 && i4 > 0) || (i2 > 0 && i4 < 0)
                                    {
                                        i3 -= 1;
                                        i4 += i2;
                                        (i3, i4)
                                    } else {
                                        (i3, i4)
                                    }
                                }
                                Mode::Trunc => (i3, i4),
                                Mode::Ceil => {
                                    if (i2 < 0 && i4 < 0) || (i2 > 0 && i4 > 0)
                                    {
                                        i3 += 1;
                                        i4 -= i2;
                                        (i3, i4)
                                    } else {
                                        (i3, i4)
                                    }
                                }
                            };
                            let int3 = mchn.mk_int(i3 as isize).unwrap();
                            let int4 = mchn.mk_int(i4 as isize).unwrap();
                            (int3, int4)
                        }
                        _ => {
                            let i1 = Int::from(i1);
                            let i2 = Int::from(i2);
                            let (i3, i4) = match mode {
                                Mode::Floor => i1.div_rem_floor(&i2),
                                Mode::Trunc => i1.div_rem(&i2),
                                Mode::Ceil => i1.div_rem_ceil(&i2),
                            };
                            let int3 = mchn.mk_int(i3).unwrap();
                            let int4 = mchn.mk_int(i4).unwrap();
                            (int3, int4)
                        }
                    }
                }
                (Some(i1), None) => {
                    let i1 = Int::from(i1);
                    let i2 = mchn.get_int(&int2).unwrap();
                    let (i3, i4) = match mode {
                        Mode::Floor => i1.div_rem_floor(i2),
                        Mode::Trunc => i1.div_rem(i2),
                        Mode::Ceil => i1.div_rem_ceil(i2),
                    };
                    let int3 = mchn.mk_int(i3).unwrap();
                    let int4 = mchn.mk_int(i4).unwrap();
                    (int3, int4)
                }
                (None, Some(i2)) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = Int::from(i2);
                    let (i3, i4) = match mode {
                        Mode::Floor => i1.div_rem_floor(&i2),
                        Mode::Trunc => i1.div_rem(&i2),
                        Mode::Ceil => i1.div_rem_ceil(&i2),
                    };
                    let int3 = mchn.mk_int(i3).unwrap();
                    let int4 = mchn.mk_int(i4).unwrap();
                    (int3, int4)
                }
                (None, None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    let (i3, i4) = match mode {
                        Mode::Floor => i1.div_rem_floor(i2),
                        Mode::Trunc => i1.div_rem(i2),
                        Mode::Ceil => i1.div_rem_ceil(i2),
                    };
                    let int3 = mchn.mk_int(i3).unwrap();
                    let int4 = mchn.mk_int(i4).unwrap();
                    (int3, int4)
                }
            };
            match (int3.tag(), int4.tag()) {
                (con::int::Huge, _) | (_, con::int::Huge) => {
                    use self::con::int;

                    let reserve = 4 * mchn.regs.len();
                    let limit =
                        (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                    let len = mchn.strgs.ints.len();
                    if len >= limit {
                        return resource_err(mchn, "integer");
                    }
                }
                _ => (),
            }
            for (a, int) in [(addr::reg(3), int3), (addr::reg(4), int4)] {
                let c = con::from_int(int);
                let cell = cell::from_con(c);
                mchn.regs[5] = cell;
                mchn.unify(a, addr::reg(5));
                if mchn.fail {
                    break;
                }
            }
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn exp(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_exp", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let exp = |mchn: &mut Machine, mut b: Int, mut e: Int| -> con::Int {
        if e.to_u64().is_none() {
            log::debug!("exp: Expecting OOM")
        }
        let mut r = Int::from(1);
        while !e.is_zero() {
            if e.is_odd() {
                r *= b.clone();
            }
            b *= b.clone();
            e >>= 1;
        }
        mchn.mk_int(r).unwrap()
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            match (int0.get_tiny(), int2.get_tiny()) {
                (Some(i0), Some(i2)) => {
                    if i0 >= 0 && i2 <= 0 && i0 != i2 {
                        return fail(mchn);
                    }
                }
                (Some(i0), None) => {
                    let i2 = mchn.get_int(&int2).unwrap();
                    if i0 >= 0 && i2.is_negative() {
                        return fail(mchn);
                    }
                }
                (None, Some(i2)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    if i0.is_positive() && i2 <= 0 {
                        return fail(mchn);
                    }
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    if i0.is_positive() && i2.is_negative() {
                        return fail(mchn);
                    }
                }
            }
            instantiation_err(mchn)
        }
        (cell::Ref, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            match (int1.get_tiny(), int2.get_tiny()) {
                (Some(i1), Some(i2)) => {
                    if i1 % 2 == 0 && i2 <= 0 && i1 != i2 {
                        return fail(mchn);
                    }
                    if i1 <= 0 && (i2 != -1 && i2 != 1) {
                        return fail(mchn);
                    }
                }
                (Some(i1), None) => {
                    let i2 = mchn.get_int(&int2).unwrap();
                    if i1 % 2 == 0 && i2.is_negative() {
                        return fail(mchn);
                    }
                    if i1 <= 0 && i2.is_negative() {
                        return fail(mchn);
                    }
                }
                (None, Some(i2)) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i1.is_even() && i2 <= 0 {
                        return fail(mchn);
                    }
                    if i1.is_negative() && (i2 != -1 && i2 != 1) {
                        return fail(mchn);
                    }
                }
                (None, None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    if i1.is_even() && i2.is_negative() {
                        return fail(mchn);
                    }
                    if i1.is_negative() {
                        return fail(mchn);
                    }
                }
            }
            instantiation_err(mchn)
        }
        (cell::Con, cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    if i1 < 0 {
                        if !(i0 == -1 || i0 == 1) {
                            return fail(mchn);
                        }
                        let i2 = if (-i1) % 2 == 0 { 1 } else { i0 };
                        mchn.mk_int(i2 as isize).unwrap()
                    } else if i1 == 0 {
                        mchn.mk_int(1).unwrap()
                    } else if i1 == 1 {
                        int0
                    } else if i0 == 0 {
                        int0
                    } else {
                        if let Ok(i1) = u32::try_from(i1) {
                            match i0.checked_pow(i1) {
                                Some(i2) => mchn.mk_int(i2 as isize).unwrap(),
                                None => {
                                    let i0 = Int::from(i0);
                                    mchn.mk_int(i0.pow(i1)).unwrap()
                                }
                            }
                        } else {
                            exp(mchn, Int::from(i0), Int::from(i1))
                        }
                    }
                }
                (Some(i0), None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i1.is_negative() {
                        if !(i0 == -1 || i0 == 1) {
                            return fail(mchn);
                        }
                        let i2 = if i1.is_even() { 1 } else { i0 };
                        mchn.mk_int(i2 as isize).unwrap()
                    } else if i1.is_zero() {
                        unreachable!()
                    } else if i1.is_one() {
                        unreachable!()
                    } else if i0 == 0 {
                        int0
                    } else {
                        exp(mchn, Int::from(i0), i1.clone())
                    }
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    if i0.is_zero() {
                        unreachable!()
                    } else if i1 < 0 {
                        return fail(mchn);
                    } else if i1 == 0 {
                        mchn.mk_int(1).unwrap()
                    } else if i1 == 1 {
                        int0
                    } else {
                        let i0 = i0.clone();
                        if let Ok(i1) = u32::try_from(i1) {
                            mchn.mk_int(i0.pow(i1)).unwrap()
                        } else {
                            exp(mchn, i0, Int::from(i1))
                        }
                    }
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i0.is_zero() {
                        unreachable!()
                    } else if i1.is_negative() {
                        return fail(mchn);
                    } else if i1.is_zero() {
                        unreachable!()
                    } else if i1.is_one() {
                        unreachable!()
                    } else {
                        exp(mchn, i0.clone(), i1.clone())
                    }
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _, _)
        | (_, cell::Lis | cell::Str, _)
        | (_, _, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn nrt(mchn: &mut Machine) -> Option<Pa> {
    use crate::debug::P;

    enum Mode {
        Floor,
        Ceil,
    }
    let pi = ("$integer_nrt", 4);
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
    let a2 = mchn.deref(addr::reg(2));
    let a3 = mchn.deref(addr::reg(3));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let cell3 = *mchn.store(a3);
    let mode = match cell0.tag() {
        cell::Ref => None,
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let con::Atom = c0.tag() else { return fail(mchn) };
            let atom = unsafe { con::atom::from_raw(c0.value()) };
            let mode = match &*P(&*mchn, &atom) {
                "floor" => Mode::Floor,
                "ceil" => Mode::Ceil,
                _ => return fail(mchn),
            };
            Some(mode)
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    for cell in [cell1, cell2, cell3] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let Some(mode) = mode else { return instantiation_err(mchn) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int3 = match (int1.get_tiny(), int2.get_tiny()) {
                (Some(i1), Some(i2)) => {
                    if !(i1 > 0) {
                        return fail(mchn);
                    }
                    let n = u32::try_from(i1).unwrap();
                    let a = Int::from(i2);
                    let r = match a.root(n) {
                        Some(i3) => i3,
                        None => return fail(mchn),
                    };
                    let i3 = match mode {
                        Mode::Floor => r,
                        Mode::Ceil => {
                            if a != r.clone().pow(n) {
                                r + 1
                            } else {
                                r
                            }
                        }
                    };
                    mchn.mk_int(i3).unwrap()
                }
                (Some(i1), None) => {
                    if !(i1 > 0) {
                        return fail(mchn);
                    }
                    let i2 = mchn.get_int(&int2).unwrap();
                    let n = u32::try_from(i1).unwrap();
                    let a = i2.clone();
                    let r = match a.root(n) {
                        Some(i3) => i3,
                        None => return fail(mchn),
                    };
                    let i3 = match mode {
                        Mode::Floor => r,
                        Mode::Ceil => {
                            if a != r.clone().pow(n) {
                                r + 1
                            } else {
                                r
                            }
                        }
                    };
                    mchn.mk_int(i3).unwrap()
                }
                (None, Some(i2)) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if !i1.is_positive() {
                        return fail(mchn);
                    }
                    let n = i1.to_u32().unwrap();
                    let a = Int::from(i2);
                    let r = match a.root(n) {
                        Some(i3) => i3,
                        None => return fail(mchn),
                    };
                    let i3 = match mode {
                        Mode::Floor => r,
                        Mode::Ceil => {
                            if a != r.clone().pow(n) {
                                r + 1
                            } else {
                                r
                            }
                        }
                    };
                    mchn.mk_int(i3).unwrap()
                }
                (None, None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if !i1.is_positive() {
                        return fail(mchn);
                    }
                    let i2 = mchn.get_int(&int2).unwrap();
                    let n = i1.to_u32().unwrap();
                    let a = i2.clone();
                    let r = match a.root(n) {
                        Some(i3) => i3,
                        None => return fail(mchn),
                    };
                    let i3 = match mode {
                        Mode::Floor => r,
                        Mode::Ceil => {
                            if a != r.clone().pow(n) {
                                r + 1
                            } else {
                                r
                            }
                        }
                    };
                    mchn.mk_int(i3).unwrap()
                }
            };
            if let con::int::Huge = int3.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c3 = con::from_int(int3);
            let cell3 = cell::from_con(c3);
            mchn.regs[4] = cell3;
            mchn.unify(addr::reg(3), addr::reg(4));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn log(mchn: &mut Machine) -> Option<Pa> {
    use crate::debug::P;

    enum Mode {
        Floor,
        Ceil,
    }
    let pi = ("$integer_log", 4);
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
    let a2 = mchn.deref(addr::reg(2));
    let a3 = mchn.deref(addr::reg(3));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let cell3 = *mchn.store(a3);
    let exp = |mut b: Int, mut e: u64| -> Int {
        match u32::try_from(e) {
            Ok(e) => b.pow(e),
            Err(_) => {
                let mut r = Int::from(1);
                while e != 0 {
                    if e % 2 == 1 {
                        r *= b.clone();
                    }
                    b *= b.clone();
                    e >>= 1;
                }
                r
            }
        }
    };
    let log = |mode, b: Int, m: Int| -> Int {
        let mut n =
            (m.bits() - 1) / if b == Int::from(2) { 1 } else { b.bits() };
        debug_assert!(exp(b.clone(), n) <= m);
        let n0 = n;
        let n = loop {
            match exp(b.clone(), n).cmp(&m) {
                Ordering::Less => n += 1,
                Ordering::Equal => break n,
                Ordering::Greater => {
                    break match mode {
                        Mode::Floor => n - 1,
                        Mode::Ceil => n,
                    };
                }
            }
        };
        log::debug!("log: {} -> {}", n0, n);
        Int::from(n)
    };
    let mode = match cell0.tag() {
        cell::Ref => None,
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let con::Atom = c0.tag() else { return fail(mchn) };
            let atom = unsafe { con::atom::from_raw(c0.value()) };
            let mode = match &*P(&*mchn, &atom) {
                "floor" => Mode::Floor,
                "ceil" => Mode::Ceil,
                _ => return fail(mchn),
            };
            Some(mode)
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    for cell in [cell1, cell2, cell3] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let Some(mode) = mode else { return instantiation_err(mchn) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int3 = match (int1.get_tiny(), int2.get_tiny()) {
                (Some(i1), Some(i2)) => {
                    if !(i1 > 0 && i1 != 1) {
                        return fail(mchn);
                    }
                    if !(i2 > 0) {
                        return fail(mchn);
                    }
                    let i3 = log(mode, Int::from(i1), Int::from(i2));
                    mchn.mk_int(i3).unwrap()
                }
                (Some(i1), None) => {
                    if !(i1 > 0 && i1 != 1) {
                        return fail(mchn);
                    }
                    let i2 = mchn.get_int(&int2).unwrap();
                    if !i2.is_positive() {
                        return fail(mchn);
                    }
                    let i3 = log(mode, Int::from(i1), i2.clone());
                    mchn.mk_int(i3).unwrap()
                }
                (None, Some(i2)) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if !(i1.is_positive() && !i1.is_one()) {
                        return fail(mchn);
                    }
                    if !(i2 > 0) {
                        return fail(mchn);
                    }
                    let i3 = log(mode, i1.clone(), Int::from(i2));
                    mchn.mk_int(i3).unwrap()
                }
                (None, None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if !(i1.is_positive() && !i1.is_one()) {
                        return fail(mchn);
                    }
                    let i2 = mchn.get_int(&int2).unwrap();
                    if !i2.is_positive() {
                        return fail(mchn);
                    }
                    let i3 = log(mode, i1.clone(), i2.clone());
                    mchn.mk_int(i3).unwrap()
                }
            };
            if let con::int::Huge = int3.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c3 = con::from_int(int3);
            let cell3 = cell::from_con(c3);
            mchn.regs[4] = cell3;
            mchn.unify(addr::reg(3), addr::reg(4));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn gcd(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_gcd", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let gcd = |a: Int, b: Int| -> Int {
        let mut a = a.abs();
        let mut b = b.abs();
        if a.is_zero() {
            return b;
        }
        if b.is_zero() {
            return a;
        }
        let mut d = 0;
        while a.is_even() && b.is_even() {
            a >>= 1;
            b >>= 1;
            d += 1
        }
        loop {
            while a.is_even() {
                a >>= 1
            }
            while b.is_even() {
                b >>= 1
            }
            match a.cmp(&b) {
                Ordering::Less => b -= &a,
                Ordering::Equal => break,
                Ordering::Greater => a -= &b,
            }
        }
        a << d
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    let i2 = 'gcd: {
                        let mut a = i0.abs();
                        let mut b = i1.abs();
                        if a == 0 {
                            break 'gcd b;
                        }
                        if b == 0 {
                            break 'gcd a;
                        }
                        let mut d = 0;
                        while a % 2 == 0 && b % 2 == 0 {
                            a >>= 1;
                            b >>= 1;
                            d += 1
                        }
                        loop {
                            while a % 2 == 0 {
                                a >>= 1
                            }
                            while b % 2 == 0 {
                                b >>= 1
                            }
                            match a.cmp(&b) {
                                Ordering::Less => b -= a,
                                Ordering::Equal => break,
                                Ordering::Greater => a -= b,
                            }
                        }
                        a << d
                    };
                    mchn.mk_int(i2 as isize).unwrap()
                }
                (Some(i0), None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = gcd(Int::from(i0), i1.clone());
                    mchn.mk_int(i2).unwrap()
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i2 = gcd(i0.clone(), Int::from(i1));
                    mchn.mk_int(i2).unwrap()
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = gcd(i0.clone(), i1.clone());
                    mchn.mk_int(i2).unwrap()
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn lcm(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_lcm", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let lcm = |a: Int, b: Int| -> Int {
        let mut a = a.abs();
        let mut b = b.abs();
        if a.is_zero() {
            return b;
        }
        if b.is_zero() {
            return a;
        }
        let a0 = a.clone();
        let b0 = b.clone();
        let mut d = 0;
        while a.is_even() && b.is_even() {
            a >>= 1;
            b >>= 1;
            d += 1
        }
        loop {
            while a.is_even() {
                a >>= 1
            }
            while b.is_even() {
                b >>= 1
            }
            match a.cmp(&b) {
                Ordering::Less => b -= &a,
                Ordering::Equal => break,
                Ordering::Greater => a -= &b,
            }
        }
        let g = a << d;
        match a0.cmp(&b0) {
            Ordering::Less => a0 * (b0 / g),
            Ordering::Equal => a0 * (b0 / g),
            Ordering::Greater => (a0 / g) * b0,
        }
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    let i2 = 'lcm: {
                        let mut a = i0.abs();
                        let mut b = i1.abs();
                        if a == 0 {
                            break 'lcm b;
                        }
                        if b == 0 {
                            break 'lcm a;
                        }
                        let a0 = a;
                        let b0 = b;
                        let mut d = 0;
                        while a % 2 == 0 && b % 2 == 0 {
                            a >>= 1;
                            b >>= 1;
                            d += 1
                        }
                        loop {
                            while a % 2 == 0 {
                                a >>= 1
                            }
                            while b % 2 == 0 {
                                b >>= 1
                            }
                            match a.cmp(&b) {
                                Ordering::Less => b -= a,
                                Ordering::Equal => break,
                                Ordering::Greater => a -= b,
                            }
                        }
                        let g = a << d;
                        match a0.cmp(&b0) {
                            Ordering::Less => a0 * (b0 / g),
                            Ordering::Equal => a0 * (b0 / g),
                            Ordering::Greater => (a0 / g) * b0,
                        }
                    };
                    mchn.mk_int(i2 as isize).unwrap()
                }
                (Some(i0), None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = lcm(Int::from(i0), i1.clone());
                    mchn.mk_int(i2).unwrap()
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i2 = lcm(i0.clone(), Int::from(i1));
                    mchn.mk_int(i2).unwrap()
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = lcm(i0.clone(), i1.clone());
                    mchn.mk_int(i2).unwrap()
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn abs(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_abs", 2);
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
    for cell in [cell0, cell1] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    if cell1.tag() == cell::Con {
        let c1 = unsafe { con::from_raw(cell1.value()) };
        let int1 = unsafe { con::int::from_raw(c1.value()) };
        match int1.get_tiny() {
            Some(i1) => {
                if i1 < 0 {
                    return fail(mchn);
                }
            }
            None => {
                let i1 = mchn.get_int(&int1).unwrap();
                if i1.is_negative() {
                    return fail(mchn);
                }
            }
        }
    }
    match cell0.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = match int0.get_tiny() {
                Some(i0) => {
                    let i1 = i0.unsigned_abs();
                    mchn.mk_int(i1 as isize).unwrap()
                }
                None => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = i0.abs();
                    mchn.mk_int(i1).unwrap()
                }
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[2] = cell1;
            mchn.unify(addr::reg(1), addr::reg(2));
            None
        }
        cell::Lis | cell::Str => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn sgn(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_sgn", 2);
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
    // let resource_err = |mchn: &mut Machine, resource: &str| -> Option<Pa> {
    //     let resource = mchn.mk_atom(resource).unwrap();
    //     let pi = match mchn.code_pi(mchn.p) {
    //         Some(pi) => pi,
    //         None => {
    //             let name = mchn.mk_atom(pi.0).unwrap();
    //             let arity = Arity::try_from(pi.1).unwrap();
    //             Pi::from((name, arity))
    //         }
    //     };
    //     let cell = mchn.resource_error(resource, pi);
    //     Some(mchn.throw(cell))
    // };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    for cell in [cell0, cell1] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    if cell1.tag() == cell::Con {
        let c1 = unsafe { con::from_raw(cell1.value()) };
        let int1 = unsafe { con::int::from_raw(c1.value()) };
        let Some(i1) = int1.get_tiny() else { return fail(mchn) };
        match i1 {
            -1 | 0 | 1 => (),
            _ => return fail(mchn),
        }
    }
    match cell0.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = match int0.get_tiny() {
                Some(i0) => {
                    let i1 = match i0.cmp(&0) {
                        Ordering::Less => -1,
                        Ordering::Equal => 0,
                        Ordering::Greater => 1,
                    };
                    mchn.mk_int(i1 as isize).unwrap()
                }
                None => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = match i0 {
                        i0 if i0.is_negative() => -1,
                        i0 if i0.is_zero() => 0,
                        i0 if i0.is_positive() => 1,
                        _ => unreachable!(),
                    };
                    mchn.mk_int(i1 as isize).unwrap()
                }
            };
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[2] = cell1;
            mchn.unify(addr::reg(1), addr::reg(2));
            None
        }
        cell::Lis | cell::Str => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

#[allow(unreachable_patterns)]
pub(super) fn max(mchn: &mut Machine) -> Option<Pa> {
    use core::cmp;

    let pi = ("$integer_max", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    let i2 = cmp::max(i0, i1);
                    mchn.mk_int(i2 as isize).unwrap()
                }
                (Some(_), None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i1.is_positive() { int1 } else { int0 }
                }
                (None, Some(_)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    if i0.is_positive() { int0 } else { int1 }
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i0 >= i1 { int0 } else { int1 }
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int1 = match (int0.get_tiny(), int2.get_tiny()) {
                (Some(i0), Some(i2)) => match i0.cmp(&i2) {
                    Ordering::Less => int2,
                    Ordering::Equal => return instantiation_err(mchn),
                    Ordering::Greater => return fail(mchn),
                },
                (Some(_), None) => {
                    let i2 = mchn.get_int(&int2).unwrap();
                    match () {
                        () if i2.is_negative() => return fail(mchn),
                        () if i2.is_positive() => int2,
                        _ => unreachable!(),
                    }
                }
                (None, Some(_)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    match () {
                        () if i0.is_negative() => int2,
                        () if i0.is_positive() => return fail(mchn),
                        _ => unreachable!(),
                    }
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    match i0.cmp(i2) {
                        Ordering::Less => int2,
                        Ordering::Equal => return instantiation_err(mchn),
                        Ordering::Greater => return fail(mchn),
                    }
                }
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(addr::reg(1), addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int0 = match (int1.get_tiny(), int2.get_tiny()) {
                (Some(i1), Some(i2)) => match i1.cmp(&i2) {
                    Ordering::Less => int2,
                    Ordering::Equal => return instantiation_err(mchn),
                    Ordering::Greater => return fail(mchn),
                },
                (Some(_), None) => {
                    let i2 = mchn.get_int(&int2).unwrap();
                    match () {
                        () if i2.is_negative() => return fail(mchn),
                        () if i2.is_positive() => int2,
                        _ => unreachable!(),
                    }
                }
                (None, Some(_)) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    match () {
                        () if i1.is_negative() => int2,
                        () if i1.is_positive() => return fail(mchn),
                        _ => unreachable!(),
                    }
                }
                (None, None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    match i1.cmp(i2) {
                        Ordering::Less => int2,
                        Ordering::Equal => return instantiation_err(mchn),
                        Ordering::Greater => return fail(mchn),
                    }
                }
            };
            if let con::int::Huge = int0.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c0 = con::from_int(int0);
            let cell0 = cell::from_con(c0);
            mchn.regs[3] = cell0;
            mchn.unify(addr::reg(0), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _, _)
        | (_, cell::Lis | cell::Str, _)
        | (_, _, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

#[allow(unreachable_patterns)]
pub(super) fn min(mchn: &mut Machine) -> Option<Pa> {
    use core::cmp;

    let pi = ("$integer_min", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    let i2 = cmp::min(i0, i1);
                    mchn.mk_int(i2 as isize).unwrap()
                }
                (Some(_), None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i1.is_negative() { int1 } else { int0 }
                }
                (None, Some(_)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    if i0.is_negative() { int0 } else { int1 }
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i1 = mchn.get_int(&int1).unwrap();
                    if i0 <= i1 { int0 } else { int1 }
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int1 = match (int0.get_tiny(), int2.get_tiny()) {
                (Some(i0), Some(i2)) => match i0.cmp(&i2) {
                    Ordering::Less => return fail(mchn),
                    Ordering::Equal => return instantiation_err(mchn),
                    Ordering::Greater => int2,
                },
                (Some(_), None) => {
                    let i2 = mchn.get_int(&int2).unwrap();
                    match () {
                        () if i2.is_negative() => int2,
                        () if i2.is_positive() => return fail(mchn),
                        _ => unreachable!(),
                    }
                }
                (None, Some(_)) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    match () {
                        () if i0.is_negative() => return fail(mchn),
                        () if i0.is_positive() => int2,
                        _ => unreachable!(),
                    }
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    match i0.cmp(i2) {
                        Ordering::Less => return fail(mchn),
                        Ordering::Equal => return instantiation_err(mchn),
                        Ordering::Greater => int2,
                    }
                }
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(addr::reg(1), addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int0 = match (int1.get_tiny(), int2.get_tiny()) {
                (Some(i1), Some(i2)) => match i1.cmp(&i2) {
                    Ordering::Less => return fail(mchn),
                    Ordering::Equal => return instantiation_err(mchn),
                    Ordering::Greater => int2,
                },
                (Some(_), None) => {
                    let i2 = mchn.get_int(&int2).unwrap();
                    match () {
                        () if i2.is_negative() => int2,
                        () if i2.is_positive() => return fail(mchn),
                        _ => unreachable!(),
                    }
                }
                (None, Some(_)) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    match () {
                        () if i1.is_negative() => return fail(mchn),
                        () if i1.is_positive() => int2,
                        _ => unreachable!(),
                    }
                }
                (None, None) => {
                    let i1 = mchn.get_int(&int1).unwrap();
                    let i2 = mchn.get_int(&int2).unwrap();
                    match i1.cmp(i2) {
                        Ordering::Less => return fail(mchn),
                        Ordering::Equal => return instantiation_err(mchn),
                        Ordering::Greater => int2,
                    }
                }
            };
            if let con::int::Huge = int0.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c0 = con::from_int(int0);
            let cell0 = cell::from_con(c0);
            mchn.regs[3] = cell0;
            mchn.unify(addr::reg(0), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _, _)
        | (_, cell::Lis | cell::Str, _)
        | (_, _, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn shl(mchn: &mut Machine) -> Option<Pa> {
    use core::ops::{ShlAssign, ShrAssign};

    let pi = ("$integer_shl", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let shl = |int0: Int, int1: Int| -> Int {
        let (int0, op): (_, for<'a> fn(&'a mut _, _)) = if !int0.is_negative() {
            (int0, ShlAssign::shl_assign)
        } else {
            (-int0, ShrAssign::shr_assign)
        };
        {
            let mut int0 = int0;
            let mut int = int1;
            loop {
                match int0.to_usize() {
                    Some(int0) => {
                        op(&mut int, int0);
                        break;
                    }
                    None => {
                        op(&mut int, usize::MAX);
                        int0 -= usize::MAX;
                    }
                }
            }
            int
        }
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    // shl(mchn, Int::from(i0), Int::from(i1))
                    let bits1 =
                        i1.unsigned_abs().checked_ilog2().unwrap_or(0) as usize;
                    let bits0 = i0.unsigned_abs() as usize;
                    if 1 + bits0 + bits1 >= isize::BITS as usize {
                        let i2 = shl(Int::from(i0), Int::from(i1));
                        mchn.mk_int(i2).unwrap()
                    } else {
                        let i2 = if i0 >= 0 {
                            (i1 as isize) << i0 as u32
                        } else {
                            (i1 as isize) >> (-i0) as u32
                        };
                        mchn.mk_int(i2).unwrap()
                    }
                }
                (Some(i0), None) => {
                    let i0 = Int::from(i0);
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    let i2 = shl(i0, i1);
                    mchn.mk_int(i2).unwrap()
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = Int::from(i1);
                    let i2 = shl(i0, i1);
                    mchn.mk_int(i2).unwrap()
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    let i2 = shl(i0, i1);
                    mchn.mk_int(i2).unwrap()
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn shr(mchn: &mut Machine) -> Option<Pa> {
    use core::ops::{ShlAssign, ShrAssign};

    let pi = ("$integer_shr", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let shr = |int0: Int, int1: Int| -> Int {
        let (int0, op): (_, for<'a> fn(&'a mut _, _)) = if !int0.is_negative() {
            (int0, ShrAssign::shr_assign)
        } else {
            (-int0, ShlAssign::shl_assign)
        };
        {
            let mut int0 = int0;
            let mut int = int1;
            loop {
                match int0.to_usize() {
                    Some(int0) => {
                        op(&mut int, int0);
                        break;
                    }
                    None => {
                        op(&mut int, usize::MAX);
                        int0 -= usize::MAX;
                    }
                }
            }
            int
        }
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    // shr(mchn, Int::from(i0), Int::from(i1))
                    let bits1 =
                        i1.unsigned_abs().checked_ilog2().unwrap_or(0) as usize;
                    let bits0 = i0.unsigned_abs() as usize;
                    if 1 + bits0 + bits1 >= usize::BITS as usize {
                        let i2 = shr(Int::from(i0), Int::from(i1));
                        mchn.mk_int(i2).unwrap()
                    } else {
                        let i2 = if i0 >= 0 {
                            (i1 as isize) >> i0 as u32
                        } else {
                            (i1 as isize) << (-i0) as u32
                        };
                        mchn.mk_int(i2).unwrap()
                    }
                }
                (Some(i0), None) => {
                    let i0 = Int::from(i0);
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    let i2 = shr(i0, i1);
                    mchn.mk_int(i2).unwrap()
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = Int::from(i1);
                    let i2 = shr(i0, i1);
                    mchn.mk_int(i2).unwrap()
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    let i2 = shr(i0, i1);
                    mchn.mk_int(i2).unwrap()
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

#[allow(unreachable_patterns)]
pub(super) fn xor(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_xor", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    let xor = |mchn: &mut Machine, m: con::Int, n: con::Int| -> con::Int {
        match (m.get_tiny(), n.get_tiny()) {
            (Some(m), Some(n)) => mchn.mk_int((m ^ n) as isize).unwrap(),
            (Some(m), None) => {
                let m = Int::from(m);
                let n = mchn.get_int(&n).unwrap();
                let p = m ^ n;
                mchn.mk_int(p).unwrap()
            }
            (None, Some(n)) => {
                let m = mchn.get_int(&m).unwrap();
                let n = Int::from(n);
                let p = m ^ n;
                mchn.mk_int(p).unwrap()
            }
            (None, None) => {
                let m = mchn.get_int(&m).unwrap();
                let n = mchn.get_int(&n).unwrap();
                let p = m.clone() ^ n;
                mchn.mk_int(p).unwrap()
            }
        }
    };
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag(), cell2.tag()) {
        (cell::Ref, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = xor(mchn, int0, int1);
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int1 = xor(mchn, int2, int0);
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(a1, addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = unsafe { con::int::from_raw(c2.value()) };
            let int0 = xor(mchn, int2, int1);
            if let con::int::Huge = int0.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c0 = con::from_int(int0);
            let cell0 = cell::from_con(c0);
            mchn.regs[3] = cell0;
            mchn.unify(a0, addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _, _)
        | (_, cell::Lis | cell::Str, _)
        | (_, _, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn ior(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_ior", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    mchn.mk_int((i0 | i1) as isize).unwrap()
                }
                (Some(i0), None) => {
                    let i0 = Int::from(i0);
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    mchn.mk_int(i0 | i1).unwrap()
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = Int::from(i1);
                    mchn.mk_int(i0 | i1).unwrap()
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    mchn.mk_int(i0 | i1).unwrap()
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn and(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_and", 3);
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
    let a2 = mchn.deref(addr::reg(2));
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    for cell in [cell0, cell1, cell2] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => instantiation_err(mchn),
        (cell::Ref, cell::Con) => instantiation_err(mchn),
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = unsafe { con::int::from_raw(c1.value()) };
            let int2 = match (int0.get_tiny(), int1.get_tiny()) {
                (Some(i0), Some(i1)) => {
                    mchn.mk_int((i0 & i1) as isize).unwrap()
                }
                (Some(i0), None) => {
                    let i0 = Int::from(i0);
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    mchn.mk_int(i0 & i1).unwrap()
                }
                (None, Some(i1)) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = Int::from(i1);
                    mchn.mk_int(i0 & i1).unwrap()
                }
                (None, None) => {
                    let i0 = mchn.get_int(&int0).unwrap().clone();
                    let i1 = mchn.get_int(&int1).unwrap().clone();
                    mchn.mk_int(i0 & i1).unwrap()
                }
            };
            if let con::int::Huge = int2.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c2 = con::from_int(int2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn ct1(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_ct1", 2);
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
    for cell in [cell0, cell1] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    if cell1.tag() == cell::Con {
        let c1 = unsafe { con::from_raw(cell1.value()) };
        let int1 = unsafe { con::int::from_raw(c1.value()) };
        match int1.get_tiny() {
            Some(i1) => {
                if i1 < 0 {
                    return fail(mchn);
                }
            }
            None => {
                let i1 = mchn.get_int(&int1).unwrap();
                if i1.is_negative() {
                    return fail(mchn);
                }
            }
        }
    }
    match cell0.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = match int0.get_tiny() {
                Some(i0) => {
                    if i0 < 0 {
                        return fail(mchn);
                    }
                    let i1 = i0.count_ones();
                    mchn.mk_int(i1 as isize).unwrap()
                }
                None => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    if i0.is_negative() {
                        return fail(mchn);
                    }
                    let i1 = i0.count_ones().unwrap();
                    mchn.mk_int(i1 as isize).unwrap()
                }
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[2] = cell1;
            mchn.unify(addr::reg(1), addr::reg(2));
            None
        }
        cell::Lis | cell::Str => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn msb(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_msb", 2);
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
    for cell in [cell0, cell1] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
                let int = unsafe { con::int::from_raw(c.value()) };
                match int.get_tiny() {
                    Some(i) => {
                        if i < 0 {
                            return fail(mchn);
                        }
                    }
                    None => {
                        let i = mchn.get_int(&int).unwrap();
                        if i.is_negative() {
                            return fail(mchn);
                        }
                    }
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    match cell0.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = match int0.get_tiny() {
                Some(i0) => {
                    if i0 == 0 {
                        return fail(mchn);
                    }
                    let i1 = {
                        let mut n = i0 >> 1;
                        let mut i = 0;
                        while n > 0 {
                            n >>= 1;
                            i += 1;
                        }
                        i
                    };
                    mchn.mk_int(i1 as isize).unwrap()
                }
                None => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    debug_assert!(i0.is_positive());
                    let i1 = i0.bits() - 1;
                    mchn.mk_int(i1 as isize).unwrap()
                }
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[2] = cell1;
            mchn.unify(addr::reg(1), addr::reg(2));
            None
        }
        cell::Lis | cell::Str => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}

pub(super) fn lsb(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$integer_lsb", 2);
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
    for cell in [cell0, cell1] {
        match cell.tag() {
            cell::Ref => (),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                if c.tag() != con::Int {
                    return fail(mchn);
                }
                let int = unsafe { con::int::from_raw(c.value()) };
                match int.get_tiny() {
                    Some(i) => {
                        if i < 0 {
                            return fail(mchn);
                        }
                    }
                    None => {
                        let i = mchn.get_int(&int).unwrap();
                        if i.is_negative() {
                            return fail(mchn);
                        }
                    }
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    // match cell1.tag() {
    //     cell::Ref => (),
    //     cell::Con => {
    //         let c1 = unsafe { con::from_raw(cell1.value()) };
    //         let int1 = unsafe { con::int::from_raw(c1.value()) };
    //         match int1.get_tiny() {
    //             Some(i1) => {
    //                 if i1 < 0 {
    //                     return fail(mchn);
    //                 }
    //             }
    //             None => {
    //                 let i1 = mchn.get_int(&int1).unwrap();
    //                 if i1.is_negative() {
    //                     return fail(mchn);
    //                 }
    //             }
    //         }
    //     }
    //     cell::Lis | cell::Str => unreachable!(),
    // }
    match cell0.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let int0 = unsafe { con::int::from_raw(c0.value()) };
            let int1 = match int0.get_tiny() {
                Some(i0) => {
                    if i0 == 0 {
                        return fail(mchn);
                    }
                    let i1 = i0.trailing_zeros();
                    mchn.mk_int(i1 as isize).unwrap()
                }
                None => {
                    let i0 = mchn.get_int(&int0).unwrap();
                    let i1 = i0.trailing_zeros().unwrap();
                    mchn.mk_int(i1 as isize).unwrap()
                }
            };
            if let con::int::Huge = int1.tag() {
                use self::con::int;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.ints.len();
                if len >= limit {
                    return resource_err(mchn, "integer");
                }
            }
            let c1 = con::from_int(int1);
            let cell1 = cell::from_con(c1);
            mchn.regs[2] = cell1;
            mchn.unify(addr::reg(1), addr::reg(2));
            None
        }
        cell::Lis | cell::Str => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}
