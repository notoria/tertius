use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use prolog::Flt;

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity, Cell};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

// use core::error;
//
// #[derive(Debug, Clone, PartialEq, Eq, Hash)]
// enum Error {
//     FloatOverflow,
//     Undefined,
//     ZeroDivisor,
// }
//
// impl fmt::Display for Error {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         match self {
//             Error::FloatOverflow => write!(f, "float_overflow"),
//             Error::Undefined => write!(f, "undefined"),
//             Error::ZeroDivisor => write!(f, "zero_divisor"),
//         }
//     }
// }
//
// impl error::Error for Error {}

pub(super) fn chars(mchn: &mut Machine) -> Option<Pa> {
    use prolog::Token;
    use prolog::lexer;

    let pi = ("$float_chars", 2);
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
        let f = {
            let syntax_err = |mchn: &mut Machine, reason| -> Cell {
                let reason = mchn.mk_atom(reason).unwrap();
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom("$float_chars").unwrap();
                        let arity = Arity::try_from(2).unwrap();
                        Pi::from((name, arity))
                    }
                };
                mchn.syntax_error(reason, pi)
            };
            let str = &*string;
            match lexer::read_token(str) {
                Ok((Token::Float(n), "")) => {
                    match n.to_f64().unwrap() {
                        f if f.is_infinite() => {
                            let cell = syntax_err(mchn, "float_overflow");
                            return Some(mchn.throw(cell));
                        }
                        f if f.is_subnormal() => {
                            let cell = syntax_err(mchn, "float_underflow");
                            return Some(mchn.throw(cell));
                        }
                        _ => (),
                    }
                    n
                }
                Ok((Token::Atom(name), str)) if &*name == "-" => {
                    match lexer::read_token(str) {
                        Ok((Token::Float(n), "")) => {
                            let n = -n;
                            match n.to_f64().unwrap() {
                                f if f.is_infinite() => {
                                    let cell =
                                        syntax_err(mchn, "float_overflow");
                                    return Some(mchn.throw(cell));
                                }
                                f if f.is_subnormal() => {
                                    let cell =
                                        syntax_err(mchn, "float_underflow");
                                    return Some(mchn.throw(cell));
                                }
                                _ => (),
                            }
                            n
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
        let flt = mchn.mk_flt(f).unwrap();
        let c = con::from_flt(flt);
        let cell = cell::from_con(c);
        mchn.regs[2] = cell;
        mchn.unify(a0, addr::reg(2));
    } else {
        let cell = mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Flt);
        let flt = unsafe { con::flt::from_raw(c.value()) };
        let float = mchn.get_flt(&flt).unwrap().to_string();
        let mut buffer = [0; 4];
        let mut list = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        for c in float.chars().rev() {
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
    let pi = ("$float_add", 3);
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
    let underflow_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = {
            let name = mchn.mk_atom("underflow").unwrap();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let name = mchn.mk_atom("float_error").unwrap();
        let cell = mchn.error(name, &[cell], pi);
        Some(mchn.throw(cell))
    };
    let overflow_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = {
            let name = mchn.mk_atom("overflow").unwrap();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let name = mchn.mk_atom("float_error").unwrap();
        let cell = mchn.error(name, &[cell], pi);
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
                if c.tag() != con::Flt {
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
            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
            let flt1 = unsafe { con::flt::from_raw(c1.value()) };
            let f0 = mchn.get_flt(&flt0).unwrap();
            let f1 = mchn.get_flt(&flt1).unwrap();
            let f2 = f0.clone() + f1;
            {
                match f2.to_f64().unwrap() {
                    f2 if f2.is_subnormal() => return underflow_err(mchn),
                    f2 if f2.is_infinite() => return overflow_err(mchn),
                    f2 if f2.is_finite() => (),
                    _ => unreachable!(),
                }
            }
            let flt2 = mchn.mk_flt(f2).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c2 = con::from_flt(flt2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
            let flt2 = unsafe { con::flt::from_raw(c2.value()) };
            let f0 = mchn.get_flt(&flt0).unwrap();
            let f2 = mchn.get_flt(&flt2).unwrap();
            let f1 = f2.clone() - f0;
            {
                match f1.to_f64().unwrap() {
                    f1 if f1.is_subnormal() => return underflow_err(mchn),
                    f1 if f1.is_infinite() => return overflow_err(mchn),
                    f1 if f1.is_finite() => (),
                    _ => unreachable!(),
                }
            }
            let flt1 = mchn.mk_flt(f1).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c1 = con::from_flt(flt1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(a1, addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let flt1 = unsafe { con::flt::from_raw(c1.value()) };
            let flt2 = unsafe { con::flt::from_raw(c2.value()) };
            let f1 = mchn.get_flt(&flt1).unwrap();
            let f2 = mchn.get_flt(&flt2).unwrap();
            let f0 = f2.clone() - f1;
            {
                match f0.to_f64().unwrap() {
                    f0 if f0.is_subnormal() => return underflow_err(mchn),
                    f0 if f0.is_infinite() => return overflow_err(mchn),
                    f0 if f0.is_finite() => (),
                    _ => unreachable!(),
                }
            }
            let flt0 = mchn.mk_flt(f0).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c0 = con::from_flt(flt0);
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
    let pi = ("$float_mul", 3);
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
    let underflow_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = {
            let name = mchn.mk_atom("underflow").unwrap();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let name = mchn.mk_atom("float_error").unwrap();
        let cell = mchn.error(name, &[cell], pi);
        Some(mchn.throw(cell))
    };
    let overflow_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = {
            let name = mchn.mk_atom("overflow").unwrap();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let name = mchn.mk_atom("float_error").unwrap();
        let cell = mchn.error(name, &[cell], pi);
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
                if c.tag() != con::Flt {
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
            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
            let flt1 = unsafe { con::flt::from_raw(c1.value()) };
            let f0 = mchn.get_flt(&flt0).unwrap();
            let f1 = mchn.get_flt(&flt1).unwrap();
            let f2 = f0.clone() * f1;
            {
                match f2.to_f64().unwrap() {
                    f2 if f2.is_subnormal() => return underflow_err(mchn),
                    f2 if f2.is_infinite() => return overflow_err(mchn),
                    f2 if f2.is_finite() => (),
                    _ => unreachable!(),
                }
            }
            let flt2 = mchn.mk_flt(f2).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c2 = con::from_flt(flt2);
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(a2, addr::reg(3));
            None
        }
        (cell::Con, cell::Ref | cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
            let flt2 = unsafe { con::flt::from_raw(c2.value()) };
            let f0 = mchn.get_flt(&flt0).unwrap();
            let f2 = mchn.get_flt(&flt2).unwrap();
            if f0.to_f64().unwrap() == 0.0 {
                return fail(mchn);
            }
            let f1 = f2.clone() / f0;
            {
                match f1.to_f64().unwrap() {
                    f1 if f1.is_subnormal() => return underflow_err(mchn),
                    f1 if f1.is_infinite() => return overflow_err(mchn),
                    f1 if f1.is_finite() => (),
                    _ => unreachable!(),
                }
            }
            let flt1 = mchn.mk_flt(f1).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c1 = con::from_flt(flt1);
            let cell1 = cell::from_con(c1);
            mchn.regs[3] = cell1;
            mchn.unify(a1, addr::reg(3));
            None
        }
        (cell::Ref | cell::Con, cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let c2 = unsafe { con::from_raw(cell2.value()) };
            let flt1 = unsafe { con::flt::from_raw(c1.value()) };
            let flt2 = unsafe { con::flt::from_raw(c2.value()) };
            let f1 = mchn.get_flt(&flt1).unwrap();
            let f2 = mchn.get_flt(&flt2).unwrap();
            if f1.to_f64().unwrap() == 0.0 {
                return fail(mchn);
            }
            let f0 = f2.clone() / f1;
            {
                match f0.to_f64().unwrap() {
                    f0 if f0.is_subnormal() => return underflow_err(mchn),
                    f0 if f0.is_infinite() => return overflow_err(mchn),
                    f0 if f0.is_finite() => (),
                    _ => unreachable!(),
                }
            }
            let flt0 = mchn.mk_flt(f0).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c0 = con::from_flt(flt0);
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

pub(super) fn sgn(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$float_sgn", 2);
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
                if c.tag() != con::Flt {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    if cell1.tag() == cell::Con {
        let c1 = unsafe { con::from_raw(cell1.value()) };
        let flt1 = unsafe { con::flt::from_raw(c1.value()) };
        let f1 = mchn.get_flt(&flt1).unwrap();
        match f1.to_f64().unwrap() {
            -1.0 | 0.0 | 1.0 => (),
            _ => return fail(mchn),
        }
    }
    match cell0.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            use core::cmp::Ordering;

            let c0 = unsafe { con::from_raw(cell0.value()) };
            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
            let f0 = mchn.get_flt(&flt0).unwrap();
            let f1 = match f0.cmp(&Flt::try_from(0.0).unwrap()) {
                Ordering::Less => -1.0,
                Ordering::Equal => 0.0,
                Ordering::Greater => 1.0,
            };
            let flt1 = mchn.mk_flt(f1).unwrap();
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c1 = con::from_flt(flt1);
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
pub(super) fn sqr(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$float_sqr", 2);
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
    let underflow_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = {
            let name = mchn.mk_atom("underflow").unwrap();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let name = mchn.mk_atom("float_error").unwrap();
        let cell = mchn.error(name, &[cell], pi);
        Some(mchn.throw(cell))
    };
    let overflow_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = {
            let name = mchn.mk_atom("overflow").unwrap();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let name = mchn.mk_atom("float_error").unwrap();
        let cell = mchn.error(name, &[cell], pi);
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
                if c.tag() != con::Flt {
                    return fail(mchn);
                }
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    }
    if cell1.tag() == cell::Con {
        let c1 = unsafe { con::from_raw(cell1.value()) };
        let flt1 = unsafe { con::flt::from_raw(c1.value()) };
        let f1 = mchn.get_flt(&flt1).unwrap();
        let f1 = f1.to_f64().unwrap();
        if f1 < 0.0 {
            return fail(mchn);
        }
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref | cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let flt0 = unsafe { con::flt::from_raw(c0.value()) };
            let flt1 = {
                let f0 = mchn.get_flt(&flt0).unwrap();
                let f1 = f0 * f0.clone();
                {
                    match f1.to_f64().unwrap() {
                        f1 if f1.is_subnormal() => return underflow_err(mchn),
                        f1 if f1.is_infinite() => return overflow_err(mchn),
                        f1 if f1.is_finite() => (),
                        _ => unreachable!(),
                    }
                }
                mchn.mk_flt(f1).unwrap()
            };
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c1 = con::from_flt(flt1);
            let cell1 = cell::from_con(c1);
            mchn.regs[2] = cell1;
            mchn.unify(a1, addr::reg(2));
            None
        }
        (cell::Ref | cell::Con, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            let flt1 = unsafe { con::flt::from_raw(c1.value()) };
            let flt0 = {
                let f1 = mchn.get_flt(&flt1).unwrap();
                let f1 = f1.to_f64().unwrap();
                let sqrt = |a: f64| -> f64 {
                    if a == 0.0 {
                        return a;
                    }
                    let mut x0 = a;
                    loop {
                        let x = (x0 + a / x0) / 2.0;
                        if x == x0 {
                            break;
                        }
                        x0 = x
                    }
                    x0
                };
                let f0 = {
                    let f0 = sqrt(f1);
                    match f0 {
                        f0 if f0.is_subnormal() => return underflow_err(mchn),
                        f0 if f0.is_infinite() => return overflow_err(mchn),
                        f0 if f0.is_finite() => (),
                        _ => unreachable!(),
                    }
                    Flt::try_from(f0).unwrap()
                };
                mchn.mk_flt(f0).unwrap()
            };
            {
                use self::con::flt;

                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.flts.len();
                if len >= limit {
                    return resource_err(mchn, "float");
                }
            }
            let c0 = con::from_flt(flt0);
            let cell0 = cell::from_con(c0);
            mchn.regs[2] = cell0;
            mchn.unify(a0, addr::reg(2));
            None
        }
        (cell::Lis | cell::Str, _) | (_, cell::Lis | cell::Str) => {
            // unreachable!()
            unsafe { core::hint::unreachable_unchecked() }
        }
    }
}
