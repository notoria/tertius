use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

// use prolog::{Flt, Int};
use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn chars(mchn: &mut Machine) -> Option<Pa> {
    use prolog::Token;
    use prolog::lexer;

    let pi = ("$number_chars", 2);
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
    {
        let cell0 = mchn.store(a0);
        match cell0.tag() {
            cell::Ref => (),
            cell::Con => {
                let c0 = unsafe { con::from_raw(cell0.value()) };
                match c0.tag() {
                    con::Flt | con::Int => (),
                    _ => return fail(mchn),
                }
            }
            _ => return fail(mchn),
        }
    }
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
    let mut ground = true;
    'tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            ground = false;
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
    if addrs
        .iter()
        .copied()
        .filter_map(|a| {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Ref => {
                    ground = false;
                    None
                }
                _ => Some(cell),
            }
        })
        .any(|cell| {
            let cell::Con = cell.tag() else { return true };
            let c = unsafe { con::from_raw(cell.value()) };
            let con::Atom = c.tag() else { return true };
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let atom = match atom.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            atom.chars().count() != 1
        })
    {
        return fail(mchn);
    }
    if ground {
        let string: String = addrs
            .into_iter()
            .map(|a| {
                let cell = *mchn.store(a);
                debug_assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let atom = unsafe { con::atom::from_raw(c.value()) };
                let atom = match atom.get_tiny() {
                    Some(atom) => atom,
                    None => &**mchn.get_atom(&atom).unwrap(),
                };
                let mut iter = atom.chars();
                let c = iter.next().unwrap();
                debug_assert_eq!(iter.next(), None);
                c
            })
            .collect();
        let c = {
            let syntax_err = |mchn: &mut Machine, reason| -> Option<Pa> {
                let reason = mchn.mk_atom(reason).unwrap();
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let cell = mchn.syntax_error(reason, pi);
                Some(mchn.throw(cell))
            };
            let str = &*string;
            match lexer::read_token(str) {
                Ok((Token::Float(n), "")) => {
                    match n.to_f64().unwrap() {
                        f if f.is_subnormal() => {
                            return syntax_err(mchn, "float_underflow");
                        }
                        f if f.is_infinite() => {
                            return syntax_err(mchn, "float_overflow");
                        }
                        _ => (),
                    }
                    let flt = mchn.mk_flt(n).unwrap();
                    {
                        use self::con::flt;

                        let reserve = 4 * mchn.regs.len();
                        let limit =
                            (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                        let len = mchn.strgs.flts.len();
                        if len >= limit {
                            return resource_err(mchn, "float");
                        }
                    }
                    con::from_flt(flt)
                }
                Ok((Token::Integer(n), "")) => {
                    let int = mchn.mk_int(n).unwrap();
                    if let con::int::Huge = int.tag() {
                        use self::con::int;

                        let reserve = 4 * mchn.regs.len();
                        let limit =
                            (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                        let len = mchn.strgs.ints.len();
                        if len >= limit {
                            return resource_err(mchn, "integer");
                        }
                    }
                    con::from_int(int)
                }
                Ok((Token::Atom(name), str)) if &*name == "-" => {
                    match lexer::read_token(str) {
                        Ok((Token::Float(n), "")) => {
                            let n = -n;
                            match n.to_f64().unwrap() {
                                f if f.is_subnormal() => {
                                    return syntax_err(mchn, "float_underflow");
                                }
                                f if f.is_infinite() => {
                                    return syntax_err(mchn, "float_overflow");
                                }
                                _ => (),
                            }
                            let flt = mchn.mk_flt(n).unwrap();
                            {
                                use self::con::flt;

                                let reserve = 4 * mchn.regs.len();
                                let limit = (1 << (flt::BITS - flt::tag::BITS))
                                    - 1
                                    - reserve;
                                let len = mchn.strgs.flts.len();
                                if len >= limit {
                                    return resource_err(mchn, "float");
                                }
                            }
                            con::from_flt(flt)
                        }
                        Ok((Token::Integer(n), "")) => {
                            let int = mchn.mk_int(-n).unwrap();
                            if let con::int::Huge = int.tag() {
                                use self::con::int;

                                let reserve = 4 * mchn.regs.len();
                                let limit = (1 << (int::BITS - int::tag::BITS))
                                    - 1
                                    - reserve;
                                let len = mchn.strgs.ints.len();
                                if len >= limit {
                                    return resource_err(mchn, "integer");
                                }
                            }
                            con::from_int(int)
                        }
                        Ok(_) => {
                            return syntax_err(mchn, "incomplete_reduction");
                        }
                        Err(e) => return syntax_err(mchn, &*e.to_string()),
                    }
                }
                Ok(_) => return syntax_err(mchn, "incomplete_reduction"),
                Err(e) => return syntax_err(mchn, &*e.to_string()),
            }
        };
        let cell = cell::from_con(c);
        mchn.regs[2] = cell;
        mchn.unify(a0, addr::reg(2));
    } else {
        let cell0 = mchn.store(a0);
        if let cell::Ref = cell0.tag() {
            return instantiation_err(mchn);
        }
        debug_assert_eq!(cell0.tag(), cell::Con);
        let c0 = unsafe { con::from_raw(cell0.value()) };
        let string = match c0.tag() {
            con::Flt => {
                let flt = unsafe { con::flt::from_raw(c0.value()) };
                mchn.get_flt(&flt).unwrap().to_string()
            }
            con::Int => {
                let int = unsafe { con::int::from_raw(c0.value()) };
                match int.get_tiny() {
                    Some(int) => int.to_string(),
                    None => {
                        let int = mchn.get_int(&int).unwrap();
                        int.to_string()
                    }
                }
            }
            _ => unreachable!(),
        };
        #[cfg(feature = "cell32")]
        {
            let reserve = 4 * mchn.regs.len();
            let limit = addr::MAX as usize - reserve;
            if mchn.h + 2 * string.chars().count() >= limit {
                return resource_err(mchn, "memory");
            }
        }
        let reserve = mchn.regs.len() + 2 * string.chars().count();
        if mchn.heap.try_reserve(reserve).is_err() {
            return resource_err(mchn, "memory");
        }
        let mut buffer = [0; 4];
        let mut list = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        for c in string.chars().rev() {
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

pub(super) fn convert(mchn: &mut Machine) -> Option<Pa> {
    use crate::debug::P;

    enum Mode {
        Flt,
        Int,
    }
    let pi = ("$number_converted", 3);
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
    let mode = if cell0.tag() == cell::Ref {
        None
    } else if cell0.tag() == cell::Con {
        let c0 = unsafe { con::from_raw(cell0.value()) };
        let con::Atom = c0.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c0.value()) };
        let mode = match &*P(&*mchn, &atom) {
            "float" => Mode::Flt,
            "integer" => Mode::Int,
            _ => return fail(mchn),
        };
        Some(mode)
    } else {
        return fail(mchn);
    };
    if cell2.tag() == cell::Con {
        let c2 = unsafe { con::from_raw(cell2.value()) };
        match c2.tag() {
            con::Flt | con::Int => (),
            _ => return fail(mchn),
        }
    } else if cell2.tag() != cell::Ref {
        return fail(mchn);
    }
    match cell1.tag() {
        cell::Ref => instantiation_err(mchn),
        cell::Con => {
            use prolog::{Flt, Int};

            let c1 = unsafe { con::from_raw(cell1.value()) };
            match c1.tag() {
                con::Flt | con::Int => (),
                _ => return fail(mchn),
            }
            let Some(mode) = mode else { return instantiation_err(mchn) };
            let c2 = match mode {
                Mode::Flt => match c1.tag() {
                    con::Flt => c1,
                    con::Int => {
                        let int1 = unsafe { con::int::from_raw(c1.value()) };
                        let f2 = match int1.get_tiny() {
                            Some(i1) => {
                                // let f2 = {
                                //     let f2 = i1 as f64;
                                //     let i2 = f2 as i64;
                                //     if i1 != i2 {
                                //         return fail(mchn);
                                //     }
                                //     f2
                                // };
                                // Flt::try_from(f2).unwrap()
                                let i1 = Int::from(i1);
                                // TODO: Avoid transition with f64;
                                match i1.to_f64() {
                                    Some(f2) if f2.is_finite() => {
                                        Flt::try_from(f2).unwrap()
                                    }
                                    _ => return fail(mchn),
                                }
                            }
                            None => {
                                let i1 = mchn.get_int(&int1).unwrap();
                                // TODO: Avoid transition with f64;
                                match i1.to_f64() {
                                    Some(f2) if f2.is_finite() => {
                                        Flt::try_from(f2).unwrap()
                                    }
                                    _ => return fail(mchn),
                                }
                            }
                        };
                        let flt2 = mchn.mk_flt(f2).unwrap();
                        {
                            use self::con::flt;

                            let reserve = 4 * mchn.regs.len();
                            let limit = (1 << (flt::BITS - flt::tag::BITS))
                                - 1
                                - reserve;
                            let len = mchn.strgs.flts.len();
                            if len >= limit {
                                return resource_err(mchn, "float");
                            }
                        }
                        con::from_flt(flt2)
                    }
                    _ => unreachable!(),
                },
                Mode::Int => match c1.tag() {
                    con::Flt => {
                        let flt1 = unsafe { con::flt::from_raw(c1.value()) };
                        let f1 = mchn.get_flt(&flt1).unwrap();
                        let i2 = {
                            // TODO: Avoid transition with f64;
                            let f2 = f1.to_f64().unwrap();
                            match Int::try_from_f64(f2) {
                                Ok(i2) => i2,
                                Err(_) => return fail(mchn),
                            }
                        };
                        let int2 = mchn.mk_int(i2).unwrap();
                        if let con::int::Huge = int2.tag() {
                            use self::con::int;

                            let reserve = 4 * mchn.regs.len();
                            let limit = (1 << (int::BITS - int::tag::BITS))
                                - 1
                                - reserve;
                            let len = mchn.strgs.ints.len();
                            if len >= limit {
                                return resource_err(mchn, "integer");
                            }
                        }
                        con::from_int(int2)
                    }
                    con::Int => c1,
                    _ => unreachable!(),
                },
            };
            let cell2 = cell::from_con(c2);
            mchn.regs[3] = cell2;
            mchn.unify(addr::reg(2), addr::reg(3));
            None
        }
        _ => fail(mchn),
    }
}
