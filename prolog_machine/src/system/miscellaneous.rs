use alloc::vec::Vec;

use crate::Arity;
use crate::constants::*;
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn info(mchn: &mut Machine) -> Option<Pa> {
    log::info!("trail {} {}", mchn.trail.len(), mchn.trail.capacity());
    log::info!("heap {} {}", mchn.heap.len(), mchn.heap.capacity());
    log::info!("stack {} {}", mchn.stack.len(), mchn.stack.capacity());
    log::info!("program {} {}", mchn.code.len(), mchn.code.capacity());
    log::info!("pi {} {}", mchn.pi_pa.len(), mchn.pi_pa.capacity());
    let len: usize = mchn
        .istorage
        .values()
        .map(|ccells| {
            ccells.len()
                + ccells.iter().map(|(_, cells)| cells.len()).sum::<usize>()
        })
        .sum();
    let cap: usize = mchn
        .istorage
        .values()
        .map(|ccells| {
            ccells.capacity()
                + ccells
                    .iter()
                    .map(|(_, cells)| cells.capacity())
                    .sum::<usize>()
        })
        .sum();
    let keys = mchn.istorage.keys();
    log::info!("istorage {} {}  {:?}", len, cap, keys);
    None
}

pub(super) fn inferences(mchn: &mut Machine) -> Option<Pa> {
    let inferences: isize = mchn.inferences.0.try_into().unwrap();
    let int = mchn.mk_int(inferences).unwrap();
    let c = cell::con::from_int(int);
    let cell = cell::from_con(c);
    mchn.regs[1] = cell;
    mchn.unify(addr::reg(0), addr::reg(1));
    None
}

pub(super) fn wall_time(mchn: &mut Machine) -> Option<Pa> {
    use std::time::SystemTime;

    let t = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    let flt = mchn.mk_flt(t).unwrap();
    let c = cell::con::from_flt(flt);
    let cell = cell::from_con(c);
    mchn.regs[1] = cell;
    mchn.unify(addr::reg(0), addr::reg(1));
    None
}

pub(super) fn operator(mchn: &mut Machine) -> Option<Pa> {
    use prolog::Atom;
    use prolog::ops::{OpAs, Priority, Specifier};

    use self::cell::con;

    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$op").unwrap();
                let arity = Arity::try_from(3).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let priority = {
        let cell0 = *mchn.store(a0);
        match cell0.tag() {
            cell::Ref => None,
            cell::Con => {
                let c0 = unsafe { cell::con::from_raw(cell0.value()) };
                let con::Int = c0.tag() else { return fail(mchn) };
                let int0 = unsafe { cell::con::int::from_raw(c0.value()) };
                let Some(i0) = int0.get_tiny() else { return fail(mchn) };
                if i0 < 0 || i0 > 1200 {
                    return fail(mchn);
                }
                Some(Priority::try_from(i0).unwrap())
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    };
    let specifier = {
        use crate::debug::P;

        let cell1 = *mchn.store(a1);
        match cell1.tag() {
            cell::Ref => None,
            cell::Con => {
                let c1 = unsafe { cell::con::from_raw(cell1.value()) };
                let con::Atom = c1.tag() else { return fail(mchn) };
                let atom = unsafe { cell::con::atom::from_raw(c1.value()) };
                let s = match &*P(&*mchn, &atom) {
                    "xfx" => Specifier::XFX,
                    "xfy" => Specifier::XFY,
                    "yfx" => Specifier::YFX,
                    "fx" => Specifier::FX,
                    "fy" => Specifier::FY,
                    "xf" => Specifier::XF,
                    "yf" => Specifier::YF,
                    _ => return fail(mchn),
                };
                Some(s)
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    };
    let name = {
        let cell2 = *mchn.store(a2);
        match cell2.tag() {
            cell::Ref => None,
            cell::Con => {
                let c2 = unsafe { cell::con::from_raw(cell2.value()) };
                let con::Atom = c2.tag() else { return fail(mchn) };
                let atom = unsafe { cell::con::atom::from_raw(c2.value()) };
                let name = match atom.get_tiny() {
                    Some(name) => Atom::from(name),
                    None => Atom::clone(mchn.get_atom(&atom).unwrap()),
                };
                Some(name)
            }
            cell::Lis | cell::Str => return fail(mchn),
        }
    };
    let Some(priority) = priority else { return instantiation_err(mchn) };
    let Some(specifier) = specifier else { return instantiation_err(mchn) };
    let Some(name) = name else { return instantiation_err(mchn) };
    match &*name {
        "," => return fail(mchn),
        "[]" | "{}" => return fail(mchn),
        "|" if priority > 0 && (priority <= 1000 || specifier.arity() < 2) => {
            return fail(mchn);
        }
        _ => (),
    }
    if priority != 0 {
        match mchn.ops.get_mut(&name) {
            Some(opsa) => {
                opsa.insert((specifier, priority));
            }
            None => {
                let mut opsa = OpAs::new();
                opsa.insert((specifier, priority));
                mchn.ops.insert(Atom::from(name), opsa);
            }
        }
    } else {
        let fixity = specifier.to_fixity();
        match mchn.ops.get_mut(&*name) {
            Some(ops) => {
                let _ops: Vec<_> = ops
                    .as_slice()
                    .iter()
                    .cloned()
                    .filter(|&(s, _)| s.to_fixity() == fixity)
                    .collect();
                for op in _ops {
                    let _ = ops.remove(&op);
                }
                if ops.is_empty() {
                    let _ = mchn.ops.remove(&*name);
                }
            }
            None => (),
        }
    }
    log::debug!("ops: {:?}", mchn.ops);
    None
}

pub(super) fn flag(mchn: &mut Machine) -> Option<Pa> {
    use crate::types::flags::{DoubleQuotes, Unknown};

    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$prolog_flag").unwrap();
                let arity = Arity::try_from(3).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let cell0 = *mchn.store(a0);
    let atom = match cell0.tag() {
        cell::Ref => return instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { cell::con::from_raw(cell0.value()) };
            if c0.tag() != cell::con::Atom {
                return fail(mchn);
            }
            unsafe { cell::con::atom::from_raw(c0.value()) }
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    let name = match atom.get_tiny() {
        Some(name) => name,
        None => &**mchn.get_atom(&atom).unwrap(),
    };
    match name {
        "put" => {
            let a1 = mchn.deref(addr::reg(1));
            let cell1 = *mchn.store(a1);
            let atom = match cell1.tag() {
                cell::Ref => return instantiation_err(mchn),
                cell::Con => {
                    let c1 = unsafe { cell::con::from_raw(cell1.value()) };
                    if c1.tag() != cell::con::Atom {
                        return fail(mchn);
                    }
                    unsafe { cell::con::atom::from_raw(c1.value()) }
                }
                cell::Lis | cell::Str => return fail(mchn),
            };
            let name = match atom.get_tiny() {
                Some(name) => name,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            match name {
                "double_quotes" => {
                    let a2 = mchn.deref(addr::reg(2));
                    let cell = *mchn.store(a2);
                    assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    let name = match atom.get_tiny() {
                        Some(name) => name,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    let value = match name {
                        "atom" => DoubleQuotes::Atom,
                        "chars" => DoubleQuotes::Chars,
                        "codes" => DoubleQuotes::Codes,
                        _ => {
                            mchn.fail = true;
                            return None;
                        }
                    };
                    mchn.flags.double_quotes = value;
                }
                "unknown" => {
                    let a2 = mchn.deref(addr::reg(2));
                    let cell = *mchn.store(a2);
                    assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    let name = match atom.get_tiny() {
                        Some(name) => name,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    let value = match name {
                        "error" => Unknown::Error,
                        "warn" => Unknown::Warn,
                        "fail" => Unknown::Fail,
                        _ => {
                            mchn.fail = true;
                            return None;
                        }
                    };
                    mchn.flags.unknown = value;
                }
                "occurs_check" => {
                    let a2 = mchn.deref(addr::reg(2));
                    let cell = *mchn.store(a2);
                    assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    let name = match atom.get_tiny() {
                        Some(name) => name,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    let value = match name {
                        "false" => false,
                        "true" => true,
                        _ => {
                            mchn.fail = true;
                            return None;
                        }
                    };
                    mchn.flags.occurs_check = value;
                }
                _ => mchn.fail = true,
            }
        }
        "get" => {
            let a1 = mchn.deref(addr::reg(1));
            let cell1 = *mchn.store(a1);
            let atom = match cell1.tag() {
                cell::Ref => return instantiation_err(mchn),
                cell::Con => {
                    let c1 = unsafe { cell::con::from_raw(cell1.value()) };
                    if c1.tag() != cell::con::Atom {
                        return fail(mchn);
                    }
                    unsafe { cell::con::atom::from_raw(c1.value()) }
                }
                cell::Lis | cell::Str => return fail(mchn),
            };
            let name = match atom.get_tiny() {
                Some(name) => name,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            let cell = match name {
                "bounded" => {
                    let value = match mchn.flags.bounded {
                        false => "false",
                        true => "true",
                    };
                    let name = mchn.mk_atom(value).unwrap();
                    let c = cell::con::from_atom(name);
                    cell::from_con(c)
                }
                "max_arity" => {
                    let arity = mchn.flags.max_arity as isize;
                    let int = cell::con::Int::try_from(arity).unwrap();
                    let c = cell::con::from_int(int);
                    cell::from_con(c)
                }
                "double_quotes" => {
                    let value = match mchn.flags.double_quotes {
                        DoubleQuotes::Atom => "atom",
                        DoubleQuotes::Chars => "chars",
                        DoubleQuotes::Codes => "codes",
                    };
                    let name = mchn.mk_atom(value).unwrap();
                    let c = cell::con::from_atom(name);
                    cell::from_con(c)
                }
                "unknown" => {
                    let value = match mchn.flags.unknown {
                        Unknown::Error => "error",
                        Unknown::Warn => "warn",
                        Unknown::Fail => "fail",
                    };
                    let name = mchn.mk_atom(value).unwrap();
                    let c = cell::con::from_atom(name);
                    cell::from_con(c)
                }
                "occurs_check" => {
                    let value = match mchn.flags.occurs_check {
                        false => "false",
                        true => "true",
                    };
                    let name = mchn.mk_atom(value).unwrap();
                    let c = cell::con::from_atom(name);
                    cell::from_con(c)
                }
                _ => {
                    mchn.fail = true;
                    return None;
                }
            };
            mchn.regs[3] = cell;
            mchn.unify(addr::reg(2), addr::reg(3));
        }
        // _ => unreachable!(),
        _ => mchn.fail = true,
    }
    None
}

pub(super) fn canonicalize(mchn: &mut Machine) -> Option<Pa> {
    use alloc::string::{String, ToString};
    use std::fs;
    use std::io;

    use self::cell::con;
    use crate::Addr;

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
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    {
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
        if addrs
            .iter()
            .copied()
            .filter_map(|a| {
                let cell = *mchn.store(a);
                match cell.tag() {
                    cell::Ref => None,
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
    }
    let (addrs, tail) = addrs_from(a0);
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
    if !ground {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$canonicalize").unwrap();
                let arity = Arity::try_from(2).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        return Some(mchn.throw(cell));
    }
    let path: String = addrs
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
    let path = match fs::canonicalize(path) {
        Ok(path) => path.into_os_string().into_string().unwrap(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$canonicalize").unwrap();
                    let arity = Arity::try_from(2).unwrap();
                    Pi::from((name, arity))
                }
            };
            let category = mchn.mk_atom("source_sink").unwrap();
            let path = *mchn.store(a0);
            let cell = mchn.existence_error(category, path, pi);
            return Some(mchn.throw(cell));
        }
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$canonicalize").unwrap();
                    let arity = Arity::try_from(2).unwrap();
                    Pi::from((name, arity))
                }
            };
            let op = mchn.mk_atom("open").unwrap();
            let ty = mchn.mk_atom("source_sink").unwrap();
            let culprit = *mchn.store(a0);
            let cell = mchn.permission_error(op, ty, culprit, pi);
            return Some(mchn.throw(cell));
        }
        Err(e) if e.kind() == io::ErrorKind::Other => {
            panic!("Other: {:?}", e)
        }
        Err(e) => panic!("Unknown error: {:?}, {:?}", e, e.to_string()),
    };
    let nil = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        let c = cell::con::from_atom(name);
        cell::from_con(c)
    };
    let mut list = nil;
    let mut buffer = [0; 4];
    for c in path.chars().rev() {
        let h = mchn.h;
        let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
        let c = cell::con::from_atom(name);
        let cell = cell::from_con(c);
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[2] = list;
    mchn.unify(a1, addr::reg(2));
    None
}

// Environment

pub(super) fn args(mchn: &mut Machine) -> Option<Pa> {
    use core::mem;

    let arguments = mem::replace(&mut mchn.environment.arguments, Vec::new());
    {
        let mut cells = Vec::new();
        let nil = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        let mut buffer = [0; 4];
        for s in arguments.iter() {
            let mut list = nil;
            for c in s.chars().rev() {
                let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
                let c = cell::con::from_atom(name);
                let cell = cell::from_con(c);
                let h = mchn.h;
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
            cells.push(list);
        }
        let mut list = nil;
        for cell in cells.into_iter().rev() {
            let h = mchn.h;
            mchn.heap.extend_from_slice(&[cell, list]);
            mchn.h += 2;
            list = cell::from_lis(h);
        }
        mchn.regs[1] = list;
        mchn.unify(addr::reg(0), addr::reg(1));
    }
    mchn.environment.arguments = arguments;
    None
}

pub(super) fn library(mchn: &mut Machine) -> Option<Pa> {
    use core::mem;

    let a0 = mchn.deref(addr::reg(0));
    if mchn.environment.library.is_none() {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$library").unwrap();
                let arity = Arity::try_from(2).unwrap();
                Pi::from((name, arity))
            }
        };
        let category = mchn.mk_atom("library").unwrap();
        let culprit = *mchn.store(a0);
        let cell = mchn.existence_error(category, culprit, pi);
        return Some(mchn.throw(cell));
    };
    let library = mem::replace(&mut mchn.environment.library, None);
    if let Some(ref library) = library {
        let nil = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        let mut list = nil;
        let mut buffer = [0; 4];
        for c in library.chars().rev() {
            let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
            let c = cell::con::from_atom(name);
            let cell = cell::from_con(c);
            let h = mchn.h;
            mchn.heap.extend_from_slice(&[cell, list]);
            mchn.h += 2;
            list = cell::from_lis(h);
        }
        mchn.regs[2] = list;
        mchn.unify(addr::reg(1), addr::reg(2));
    }
    mchn.environment.library = library;
    None
}
