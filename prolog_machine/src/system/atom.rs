use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use self::cell::con;
use self::con::atom;
use crate::constants::*;
use crate::{Addr, Arity, Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn chars(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$atom_chars", 2);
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
        let atom: String = addrs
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
        let atom = mchn.mk_atom(&*atom).unwrap();
        if let con::atom::Huge = atom.tag() {
            let reserve = 4 * mchn.regs.len();
            let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1 - reserve;
            let len = mchn.strgs.atoms.len();
            if len >= limit {
                return resource_err(mchn, "atom");
            }
        }
        let c = con::from_atom(atom);
        let cell = cell::from_con(c);
        mchn.regs[2] = cell;
        mchn.unify(a0, addr::reg(2))
    } else {
        let cell = *mchn.store(a0);
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let atom: Box<str> = match atom.get_tiny() {
            Some(atom) => Box::from(atom),
            None => Box::from(&**mchn.get_atom(&atom).unwrap()),
        };
        #[cfg(feature = "cell32")]
        {
            let reserve = 4 * mchn.regs.len();
            let limit = addr::MAX as usize - reserve;
            if mchn.h + 2 * atom.chars().count() >= limit {
                return resource_err(mchn, "memory");
            }
        }
        let reserve = mchn.regs.len() + 2 * atom.chars().count();
        if mchn.heap.try_reserve(reserve).is_err() {
            return resource_err(mchn, "memory");
        }
        let mut buffer = [0; 4];
        let mut list = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        for c in atom.chars().rev() {
            let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
            if let con::atom::Huge = name.tag() {
                let reserve = 4 * mchn.regs.len();
                let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1 - reserve;
                let len = mchn.strgs.atoms.len();
                if len >= limit {
                    return resource_err(mchn, "atom");
                }
            }
            let c = cell::con::from_atom(name);
            let cell = cell::from_con(c);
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

pub(super) fn concat(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$atom_concat", 3);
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
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    let cell2 = *mchn.store(a2);
    match cell2.tag() {
        cell::Ref => (),
        cell::Con => {
            let c2 = unsafe { con::from_raw(cell2.value()) };
            if c2.tag() != con::Atom {
                return fail(mchn);
            }
        }
        cell::Lis | cell::Str => return fail(mchn),
    }
    match (cell0.tag(), cell1.tag()) {
        (cell::Ref, cell::Ref) => instantiation_err(mchn),
        (cell::Con, cell::Ref) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            if c0.tag() != con::Atom {
                return fail(mchn);
            }
            instantiation_err(mchn)
        }
        (cell::Ref, cell::Con) => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            if c1.tag() != con::Atom {
                return fail(mchn);
            }
            instantiation_err(mchn)
        }
        (cell::Con, cell::Con) => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            let c1 = unsafe { con::from_raw(cell1.value()) };
            if !(c0.tag() == con::Atom && c1.tag() == con::Atom) {
                return fail(mchn);
            }
            let atom0 = unsafe { con::atom::from_raw(c0.value()) };
            let atom1 = unsafe { con::atom::from_raw(c1.value()) };
            let name0 = match atom0.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom0).unwrap(),
            };
            let name1 = match atom1.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom1).unwrap(),
            };
            let name = name0.to_owned() + name1;
            let atom = mchn.mk_atom(&*name).unwrap();
            let c = con::from_atom(atom);
            let cell = cell::from_con(c);
            mchn.regs[3] = cell;
            mchn.unify(a2, addr::reg(3));
            None
        }
        _ => fail(mchn),
    }
}

pub(super) fn len(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$atom_length", 2);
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
    let cell0 = *mchn.store(a0);
    let cell1 = *mchn.store(a1);
    match cell1.tag() {
        cell::Ref => (),
        cell::Con => {
            let c1 = unsafe { con::from_raw(cell1.value()) };
            if c1.tag() != con::Int {
                return fail(mchn);
            }
        }
        cell::Lis | cell::Str => return fail(mchn),
    }
    if let cell::Ref = cell0.tag() {
        return instantiation_err(mchn);
    }
    let cell::Con = cell0.tag() else { return fail(mchn) };
    let c = unsafe { con::from_raw(cell0.value()) };
    let con::Atom = c.tag() else { return fail(mchn) };
    let atom = unsafe { con::atom::from_raw(c.value()) };
    let name = match atom.get_tiny() {
        Some(atom) => atom,
        None => &**mchn.get_atom(&atom).unwrap(),
    };
    let len = name.chars().count();
    let int = cell::con::Int::try_from(len as isize).unwrap();
    let c = cell::con::from_int(int);
    let cell = cell::from_con(c);
    mchn.regs[2] = cell;
    mchn.unify(a1, addr::reg(2));
    None
}

pub(super) fn char_code(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$char_code", 2);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let representation_err = |mchn: &mut Machine| -> Option<Pa> {
        let flag = mchn.mk_atom("character_code").unwrap();
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.representation_error(flag, pi);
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
    let a = if mchn.is_unbound(a0) {
        let cell = *mchn.store(a1);
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Int = c.tag() else { return fail(mchn) };
        let int = unsafe { con::int::from_raw(c.value()) };
        let code = int.get_tiny().unwrap() as u32;
        let c = match char::try_from(code) {
            Ok(c) => c,
            Err(e) => {
                log::debug!("char_code: {} {:?}", code, e);
                return representation_err(mchn);
            }
        };
        let mut buffer = [0; 4];
        let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
        if let con::atom::Huge = name.tag() {
            let reserve = 4 * mchn.regs.len();
            let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1 - reserve;
            let len = mchn.strgs.atoms.len();
            if len >= limit {
                return resource_err(mchn, "atom");
            }
        }
        let c = cell::con::from_atom(name);
        let cell = cell::from_con(c);
        mchn.regs[2] = cell;
        a0
    } else {
        let cell = *mchn.store(a0);
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let atom = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        let mut iter = atom.chars();
        let Some(c) = iter.next() else { return fail(mchn) };
        if iter.next().is_some() {
            return fail(mchn);
        }
        let int = cell::con::Int::try_from(c as u32 as isize).unwrap();
        let c = cell::con::from_int(int);
        let cell = cell::from_con(c);
        mchn.regs[2] = cell;
        a1
    };
    mchn.unify(a, addr::reg(2));
    None
}
