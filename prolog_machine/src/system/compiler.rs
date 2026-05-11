use alloc::vec::Vec;
use core::mem;

use hashbrown::{HashMap, HashSet};

use self::cell::con;
use crate::insn::{self, pa, rg};
use crate::insn::{Insn, Rg};
use crate::insn::{chc, ctl, cut, get, put, set, swo, uni};
use crate::{Addr, Arity, Cell};
use crate::{Machine, Pa, Pi};
use crate::{addr, arity, cell};

pub(super) fn contains(mchn: &mut Machine) -> Option<Pa> {
    let con_from = |a0: Addr| -> con::Con {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Con);
        unsafe { con::from_raw(cell.value()) }
    };
    let str_from = |a0: Addr| -> (Pi, usize) {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Str);
        let i = cell.value() as usize;
        let cell = mchn.heap[i];
        debug_assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        debug_assert_eq!(c.tag(), con::Atom);
        let pi = unsafe { con::pi::from_raw(c.value()) };
        (pi, i)
    };
    let int_from = |a0: Addr| -> con::Int {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Int);
        unsafe { con::int::from_raw(c.value()) }
    };
    let atom_from = |a0: Addr| -> con::Atom {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Atom);
        unsafe { con::atom::from_raw(c.value()) }
    };
    let usize_from = |a0: Addr| -> usize {
        let int = int_from(a0);
        match int.get_tiny() {
            Some(int) => {
                assert!(int >= 0);
                int as usize
            }
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    let pi_from = |a0: Addr| -> Pi {
        let (pi, i) = str_from(a0);
        let slash = con::Atom::try_from("/").unwrap();
        assert!((pi.name(), *pi.arity()) == (slash, 2));
        let name = atom_from(addr::heap(i + 1));
        let arity = usize_from(addr::heap(i + 2));
        let arity = Arity::try_from(arity).unwrap();
        Pi::from((name, arity))
    };
    let pi = pi_from(addr::reg(0));
    mchn.fail = !mchn.pi_pa.contains_key(&pi);
    None
}

pub(super) fn relink(mchn: &mut Machine) -> Option<Pa> {
    for insn0 in mchn.code.iter_mut() {
        #[cfg(any(feature = "linear", feature = "native"))]
        {
            match insn0.tag0() {
                insn::Halt => continue,
                _ => (),
            }
        }
        let insn::Ctl = insn0.tag() else { continue };
        let insn = unsafe { ctl::from_raw(insn0.value()) };
        let insn = match insn.tag() {
            ctl::Call => {
                let mut data = insn.value();
                let pa = unsafe {
                    let value = data & ((1 << pa::BITS) - 1);
                    pa::from_raw(value)
                };
                data >>= pa::BITS;
                debug_assert_eq!(data >> rg::BITS, 0);
                let v = {
                    let value = data & ((1 << rg::BITS) - 1);
                    // rg::from_raw(value as rg::Raw)
                    value as rg::Raw
                };
                let nop = v;
                let pa::Runtime = pa.tag() else { continue };
                let pi = unsafe {
                    let value = pa.value() as cell::Raw;
                    con::pi::from_raw(value)
                };
                let Some(&pa) = mchn.pi_pa.get(&pi) else { continue };
                ctl::call(pa, nop)
            }
            ctl::Execute => {
                let data = insn.value();
                let pa = unsafe {
                    let value = data & ((1 << pa::BITS) - 1);
                    pa::from_raw(value)
                };
                debug_assert_eq!(data >> pa::BITS, 0);
                let pa::Runtime = pa.tag() else { continue };
                let pi = unsafe {
                    let value = pa.value() as cell::Raw;
                    con::pi::from_raw(value)
                };
                let Some(&pa) = mchn.pi_pa.get(&pi) else { continue };
                ctl::execute(pa)
            }
            _ => continue,
        };
        *insn0 = Insn::from(insn);
    }
    // for insn0 in mchn.code.iter_mut() {
    //     let insn::Ctl = insn0.tag() else { continue };
    //     let insn = unsafe { ctl::from_raw(insn0.value()) };
    //     let tag = insn.tag();
    //     let (ctl::Call | ctl::Execute) = tag else { continue };
    //     let pa = unsafe {
    //         let value = insn.value() & ((1 << pa::BITS) - 1);
    //         pa::from_raw(value)
    //     };
    //     let pa::Runtime = pa.tag() else { continue };
    //     let pi = unsafe {
    //         let value = pa.value() as cell::Raw;
    //         con::pi::from_raw(value)
    //     };
    //     let Some(pa) = mchn.pi_pa.get(&pi) else { continue };
    //     let insn = unsafe {
    //         ctl::from_raw(
    //             tag as insn::Raw
    //                 | ((insn.value() >> pa::BITS) << pa::BITS | pa.into_raw())
    //                     << ctl::tag::BITS,
    //         )
    //     };
    //     *insn0 = Insn::from(insn);
    // }
    None
}

pub(super) fn delink(mchn: &mut Machine) -> Option<Pa> {
    let pa_pi: HashMap<_, _> =
        mchn.pi_pa.iter().map(|(&pi, &pa)| (pa, pi)).collect();
    for insn0 in mchn.code.iter_mut() {
        #[cfg(any(feature = "linear", feature = "native"))]
        {
            match insn0.tag0() {
                insn::Halt => continue,
                _ => (),
            }
        }
        let insn::Ctl = insn0.tag() else { continue };
        let insn = unsafe { ctl::from_raw(insn0.value()) };
        let insn = match insn.tag() {
            ctl::Call => {
                let mut data = insn.value();
                let pa = unsafe {
                    let value = data & ((1 << pa::BITS) - 1);
                    pa::from_raw(value)
                };
                data >>= pa::BITS;
                debug_assert_eq!(data >> rg::BITS, 0);
                let v = {
                    let value = data & ((1 << rg::BITS) - 1);
                    // rg::from_raw(value as rg::Raw)
                    value as rg::Raw
                };
                let nop = v;
                if let pa::Runtime = pa.tag() {
                    continue;
                }
                let pi = match pa_pi.get(&pa) {
                    Some(pi) => *pi,
                    None => continue,
                };
                ctl::call(pa::runtime(pi), nop)
            }
            ctl::Execute => {
                let data = insn.value();
                let pa = unsafe {
                    let value = data & ((1 << pa::BITS) - 1);
                    pa::from_raw(value)
                };
                debug_assert_eq!(data >> pa::BITS, 0);
                if let pa::Runtime = pa.tag() {
                    continue;
                }
                let pi = match pa_pi.get(&pa) {
                    Some(pi) => *pi,
                    None => continue,
                };
                ctl::execute(pa::runtime(pi))
            }
            _ => continue,
        };
        *insn0 = Insn::from(insn);
    }
    // for insn0 in mchn.code.iter_mut() {
    //     let insn::Ctl = insn0.tag() else { continue };
    //     let insn = unsafe { ctl::from_raw(insn0.value()) };
    //     let tag = insn.tag();
    //     let (ctl::Call | ctl::Execute) = tag else {
    //         continue;
    //     };
    //     let pa = unsafe {
    //         let value = insn.value() & ((1 << pa::BITS) - 1);
    //         pa::from_raw(value)
    //     };
    //     if let pa::Runtime = pa.tag() {
    //         continue;
    //     }
    //     let pi = match pa_pi.get(&pa) {
    //         Some(pi) => *pi,
    //         None => continue,
    //     };
    //     let insn = unsafe {
    //         ctl::from_raw(
    //             tag as insn::Raw
    //                 | ((insn.value() >> pa::BITS) << pa::BITS
    //                     | pa::runtime(pi).into_raw())
    //                     << ctl::tag::BITS,
    //         )
    //     };
    //     *insn0 = Insn::from(insn);
    // }
    None
}

pub(super) fn retain(mchn: &mut Machine) -> Option<Pa> {
    let con_from = |a0: Addr| -> con::Con {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Con);
        unsafe { con::from_raw(cell.value()) }
    };
    let str_from = |a0: Addr| -> (Pi, usize) {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Str);
        let i = cell.value() as usize;
        let cell = mchn.heap[i];
        debug_assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        debug_assert_eq!(c.tag(), con::Atom);
        let pi = unsafe { con::pi::from_raw(c.value()) };
        (pi, i)
    };
    let int_from = |a0: Addr| -> con::Int {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Int);
        unsafe { con::int::from_raw(c.value()) }
    };
    let atom_from = |a0: Addr| -> con::Atom {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Atom);
        unsafe { con::atom::from_raw(c.value()) }
    };
    let usize_from = |a0: Addr| -> usize {
        let int = int_from(a0);
        match int.get_tiny() {
            Some(int) => {
                assert!(int >= 0);
                int as usize
            }
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    let pi_from = |a0: Addr| -> Pi {
        let (pi, i) = str_from(a0);
        let slash = con::Atom::try_from("/").unwrap();
        assert!((pi.name(), *pi.arity()) == (slash, 2));
        let name = atom_from(addr::heap(i + 1));
        let arity = usize_from(addr::heap(i + 2));
        let arity = Arity::try_from(arity).unwrap();
        Pi::from((name, arity))
    };
    let addrs_from = |a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), con::Atom);
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    a = mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let pis: HashSet<_> =
        addrs_from(addr::reg(0)).into_iter().map(pi_from).collect();
    pis.iter().for_each(|pi| {
        use crate::debug::P;

        if !mchn.pi_pa.contains_key(pi) {
            log::warn!("Unknown predicate: {:?}", P(&*mchn, *pi))
        }
    });
    mchn.pi_pa.retain(|pi, _| pis.contains(pi));
    mchn.gc_code();
    None
}

pub(super) fn remove(mchn: &mut Machine) -> Option<Pa> {
    let con_from = |a0: Addr| -> con::Con {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Con);
        unsafe { con::from_raw(cell.value()) }
    };
    let str_from = |a0: Addr| -> (Pi, usize) {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Str);
        let i = cell.value() as usize;
        let cell = mchn.heap[i];
        debug_assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        debug_assert_eq!(c.tag(), con::Atom);
        let pi = unsafe { con::pi::from_raw(c.value()) };
        (pi, i)
    };
    let int_from = |a0: Addr| -> con::Int {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Int);
        unsafe { con::int::from_raw(c.value()) }
    };
    let atom_from = |a0: Addr| -> con::Atom {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Atom);
        unsafe { con::atom::from_raw(c.value()) }
    };
    let usize_from = |a0: Addr| -> usize {
        let int = int_from(a0);
        match int.get_tiny() {
            Some(int) => {
                assert!(int >= 0);
                int as usize
            }
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    let pi_from = |a0: Addr| -> Pi {
        let (pi, i) = str_from(a0);
        let slash = con::Atom::try_from("/").unwrap();
        assert!((pi.name(), *pi.arity()) == (slash, 2));
        let name = atom_from(addr::heap(i + 1));
        let arity = usize_from(addr::heap(i + 2));
        let arity = Arity::try_from(arity).unwrap();
        Pi::from((name, arity))
    };
    let addrs_from = |a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), con::Atom);
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    a = mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let pis: HashSet<_> =
        addrs_from(addr::reg(0)).into_iter().map(pi_from).collect();
    pis.iter().for_each(|pi| {
        use crate::debug::P;

        if !mchn.pi_pa.contains_key(pi) {
            log::warn!("Unknown predicate: {:?}", P(&*mchn, *pi))
        }
    });
    mchn.pi_pa.retain(|pi, _| !pis.contains(pi));
    mchn.gc_code();
    None
}

pub(super) fn assemble(mchn: &mut Machine) -> Option<Pa> {
    use crate::constants::MakeAtom;
    use crate::debug::P;
    use crate::storage::{Storage, Table};

    let pi = ("$pdb_assemble", 2);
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
    // Level 1.
    let put = mchn.mk_atom("put").unwrap();
    let get = mchn.mk_atom("get").unwrap();
    let set = mchn.mk_atom("set").unwrap();
    let uni = mchn.mk_atom("unify").unwrap();
    let ctl = mchn.mk_atom("control").unwrap();
    let chc = mchn.mk_atom("choice").unwrap();
    let swo = mchn.mk_atom("switch_on").unwrap();
    let cut = mchn.mk_atom("cut").unwrap();
    // Level 2.
    let variable = mchn.mk_atom("variable").unwrap();
    let value = mchn.mk_atom("value").unwrap();
    let unsafe_value = mchn.mk_atom("unsafe_value").unwrap();
    let structure = mchn.mk_atom("structure").unwrap();
    let list = mchn.mk_atom("list").unwrap();
    let constant = mchn.mk_atom("constant").unwrap();
    let local_value = mchn.mk_atom("local_value").unwrap();
    let void = mchn.mk_atom("void").unwrap();
    let allocate = mchn.mk_atom("allocate").unwrap();
    let deallocate = mchn.mk_atom("deallocate").unwrap();
    let call = mchn.mk_atom("call").unwrap();
    let execute = mchn.mk_atom("execute").unwrap();
    let r#return = mchn.mk_atom("return").unwrap();
    let proceed = mchn.mk_atom("proceed").unwrap();
    let try_me_else = mchn.mk_atom("try_me_else").unwrap();
    let retry_me_else = mchn.mk_atom("retry_me_else").unwrap();
    let trust_me = mchn.mk_atom("trust_me").unwrap();
    let r#try = mchn.mk_atom("try").unwrap();
    let retry = mchn.mk_atom("retry").unwrap();
    let trust = mchn.mk_atom("trust").unwrap();
    let term = mchn.mk_atom("term").unwrap();
    let block = mchn.mk_atom("block").unwrap();
    let neck = mchn.mk_atom("neck").unwrap();
    let down = mchn.mk_atom("down").unwrap();
    //
    let mut cons = mem::replace(&mut mchn.strgs.cons, Storage::new());
    let mut strs = mem::replace(&mut mchn.strgs.strs, Storage::new());
    //
    let sysmap: HashMap<_, _> = {
        use super::Function;

        let map = mchn.map();
        map.values()
            .map(|&pa| {
                assert_eq!(pa.tag(), pa::Function);
                let value = (pa.value() >> arity::BITS) as u16;
                let f = unsafe { mem::transmute::<u16, Function>(value) };
                let name = mchn.mk_atom(&*alloc::format!("{:?}", f)).unwrap();
                (name, f)
            })
            .collect()
    };
    // let mchn = &*mchn;
    // let str = |name: &con::Atom| -> &str {
    //     match name.get_tiny() {
    //         Some(name) => name,
    //         None => &*mchn.get_atom(name).unwrap(),
    //     }
    // };
    //
    let con_from = |a0: Addr| -> con::Con {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Con);
        unsafe { con::from_raw(cell.value()) }
    };
    let str_from = |a0: Addr| -> (Pi, usize) {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Str);
        let i = cell.value() as usize;
        let cell = mchn.heap[i];
        debug_assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        debug_assert_eq!(c.tag(), con::Atom);
        let pi = unsafe { con::pi::from_raw(c.value()) };
        (pi, i)
    };
    let int_from = |a0: Addr| -> con::Int {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Int);
        unsafe { con::int::from_raw(c.value()) }
    };
    let atom_from = |a0: Addr| -> con::Atom {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Atom);
        unsafe { con::atom::from_raw(c.value()) }
    };
    let usize_from = |a0: Addr| -> usize {
        let int = int_from(a0);
        match int.get_tiny() {
            Some(int) => {
                assert!(int >= 0);
                int as usize
            }
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    let isize_from = |a0: Addr| -> isize {
        let int = int_from(a0);
        match int.get_tiny() {
            Some(int) => int as isize,
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_isize().unwrap()
            }
        }
    };
    let addrs_from = |a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), con::Atom);
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    a = mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let pi_from = |a0: Addr| -> Pi {
        let (pi, i) = str_from(a0);
        let slash = con::Atom::try_from("/").unwrap();
        assert!((pi.name(), *pi.arity()) == (slash, 2));
        let name = atom_from(addr::heap(i + 1));
        let arity = usize_from(addr::heap(i + 2));
        let arity = Arity::try_from(arity).unwrap();
        Pi::from((name, arity))
    };
    let pa_from = |p: usize, a0: Addr| -> Pa {
        let (pi, i) = str_from(a0);
        let (name, arity) = (pi.name(), *pi.arity());
        let name = &*P(&*mchn, &name);
        match (name, arity) {
            ("/", 2) => {
                let name = atom_from(addr::heap(i + 1));
                let arity = usize_from(addr::heap(i + 2));
                let arity = Arity::try_from(arity).unwrap();
                let pi = Pi::from((name, arity));
                pa::runtime(pi)
            }
            ("$", 2) => {
                let name = atom_from(addr::heap(i + 1));
                let arity = usize_from(addr::heap(i + 2));
                let arity = Arity::try_from(arity).unwrap();
                let f = sysmap[&name];
                pa::function(arity, f)
            }
            ("@", 2) => {
                let l = isize_from(addr::heap(i + 1));
                let p = (p as isize + l) as insn::addr::Raw;
                let arity = usize_from(addr::heap(i + 2));
                let arity = Arity::try_from(arity).unwrap();
                pa::compiled(arity, p)
            }
            _ => unreachable!(),
        }
    };
    let rg_from = |a0: Addr| -> Rg {
        let (pi, i) = str_from(a0);
        let n = usize_from(addr::heap(i + 1));
        match (pi.name().get_tiny().unwrap(), *pi.arity()) {
            ("x", 1) => rg::x(n),
            ("y", 1) => rg::y(n),
            _ => unreachable!(),
        }
    };
    let pi = pi_from(addr::reg(0));
    match (pi.name(), *pi.arity()) {
        (name, arity) if name == call && arity > 0 => {
            mchn.fail = true;
            return None;
        }
        _ => (),
    }
    let addrs = addrs_from(addr::reg(1));
    assert!(!addrs.is_empty());
    let mut code = Vec::with_capacity(addrs.len());
    let p0 = mchn.code.len();
    for (p1, addr) in addrs.into_iter().enumerate() {
        let (pi, i) = str_from(addr);
        let insn = match (pi.name(), *pi.arity()) {
            (name, 2) if name == put => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, idx) = match cell.tag() {
                    cell::Con => {
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, None)
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, Some(i))
                    }
                    _ => unreachable!(),
                };
                let r = rg_from(addr::heap(i + 2));
                assert_eq!(r.tag(), rg::X);
                let i = Arity::try_from(r.value() as usize).unwrap();
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 1) if name == variable => {
                        let j = idx.unwrap();
                        let v = rg_from(addr::heap(j + 1));
                        put::variable(v, i)
                    }
                    (name, 1) if name == value => {
                        let j = idx.unwrap();
                        let v = rg_from(addr::heap(j + 1));
                        put::value(v, i)
                    }
                    (name, 1) if name == unsafe_value => {
                        let j = idx.unwrap();
                        let v = rg_from(addr::heap(j + 1));
                        put::unsafe_value(v, i)
                    }
                    (name, 1) if name == structure => {
                        let j = idx.unwrap();
                        let pi = pi_from(addr::heap(j + 1));
                        let dot = con::Atom::try_from(".").unwrap();
                        assert!((pi.name(), *pi.arity()) != (dot, 2));
                        put::structure(pi, i)
                    }
                    (name, 0) if name == list => put::list(i),
                    (name, 1) if name == constant => {
                        let j = idx.unwrap();
                        let c = con_from(addr::heap(j + 1));
                        put::constant(c, i)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 2) if name == get => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, idx) = match cell.tag() {
                    cell::Con => {
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, None)
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, Some(i))
                    }
                    _ => unreachable!(),
                };
                let r = rg_from(addr::heap(i + 2));
                assert_eq!(r.tag(), rg::X);
                let i = Arity::try_from(r.value() as usize).unwrap();
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 1) if name == variable => {
                        let j = idx.unwrap();
                        let v = rg_from(addr::heap(j + 1));
                        get::variable(v, i)
                    }
                    (name, 1) if name == value => {
                        let j = idx.unwrap();
                        let v = rg_from(addr::heap(j + 1));
                        get::value(v, i)
                    }
                    (name, 1) if name == structure => {
                        let j = idx.unwrap();
                        let pi = pi_from(addr::heap(j + 1));
                        let dot = con::Atom::try_from(".").unwrap();
                        assert!((pi.name(), *pi.arity()) != (dot, 2));
                        get::structure(pi, i)
                    }
                    (name, 0) if name == list => get::list(i),
                    (name, 1) if name == constant => {
                        let j = idx.unwrap();
                        let c = con_from(addr::heap(j + 1));
                        get::constant(c, i)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 1) if name == set => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, i) = match cell.tag() {
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, i)
                    }
                    _ => unreachable!(),
                };
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 1) if name == variable => {
                        let v = rg_from(addr::heap(i + 1));
                        set::variable(v)
                    }
                    (name, 1) if name == value => {
                        let v = rg_from(addr::heap(i + 1));
                        set::value(v)
                    }
                    (name, 1) if name == local_value => {
                        let v = rg_from(addr::heap(i + 1));
                        set::local_value(v)
                    }
                    (name, 1) if name == constant => {
                        let c = con_from(addr::heap(i + 1));
                        set::constant(c)
                    }
                    (name, 1) if name == void => {
                        let n = usize_from(addr::heap(i + 1));
                        let n = Arity::try_from(n).unwrap();
                        set::void(n)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 1) if name == uni => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, i) = match cell.tag() {
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, i)
                    }
                    _ => unreachable!(),
                };
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 1) if name == variable => {
                        let v = rg_from(addr::heap(i + 1));
                        uni::variable(v)
                    }
                    (name, 1) if name == value => {
                        let v = rg_from(addr::heap(i + 1));
                        uni::value(v)
                    }
                    (name, 1) if name == local_value => {
                        let v = rg_from(addr::heap(i + 1));
                        uni::local_value(v)
                    }
                    (name, 1) if name == constant => {
                        let c = con_from(addr::heap(i + 1));
                        uni::constant(c)
                    }
                    (name, 1) if name == void => {
                        let n = usize_from(addr::heap(i + 1));
                        let n = Arity::try_from(n).unwrap();
                        uni::void(n)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 1) if name == ctl => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, idx) = match cell.tag() {
                    cell::Con => {
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, None)
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, Some(i))
                    }
                    _ => unreachable!(),
                };
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 1) if name == allocate => {
                        let i = idx.unwrap();
                        let nop: rg::Raw =
                            usize_from(addr::heap(i + 1)).try_into().unwrap();
                        ctl::allocate(nop)
                    }
                    (name, 0) if name == deallocate => ctl::deallocate(),
                    (name, 2) if name == call => {
                        let i = idx.unwrap();
                        let pa = pa_from(p0 + p1, addr::heap(i + 1));
                        let nop: rg::Raw =
                            usize_from(addr::heap(i + 2)).try_into().unwrap();
                        ctl::call(pa, nop)
                    }
                    (name, 1) if name == execute => {
                        let i = idx.unwrap();
                        let pa = pa_from(p0 + p1, addr::heap(i + 1));
                        ctl::execute(pa)
                    }
                    (name, 0) if name == r#return => ctl::r#return(),
                    (name, 0) if name == proceed => ctl::proceed(),
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 1) if name == chc => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, idx) = match cell.tag() {
                    cell::Con => {
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, None)
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, Some(i))
                    }
                    _ => unreachable!(),
                };
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 1) if name == try_me_else => {
                        let i = idx.unwrap();
                        let l =
                            usize_from(addr::heap(i + 1)).try_into().unwrap();
                        chc::try_me_else(l)
                    }
                    (name, 1) if name == retry_me_else => {
                        let i = idx.unwrap();
                        let l =
                            usize_from(addr::heap(i + 1)).try_into().unwrap();
                        chc::retry_me_else(l)
                    }
                    (name, 0) if name == trust_me => chc::trust_me(),
                    (name, 1) if name == r#try => {
                        let i = idx.unwrap();
                        let l =
                            usize_from(addr::heap(i + 1)).try_into().unwrap();
                        chc::r#try(l)
                    }
                    (name, 1) if name == retry => {
                        let i = idx.unwrap();
                        let l =
                            usize_from(addr::heap(i + 1)).try_into().unwrap();
                        chc::retry(l)
                    }
                    (name, 1) if name == trust => {
                        let i = idx.unwrap();
                        let l =
                            usize_from(addr::heap(i + 1)).try_into().unwrap();
                        chc::trust(l)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 1) if name == swo => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, i) = match cell.tag() {
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, i)
                    }
                    _ => unreachable!(),
                };
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 5) if name == term => {
                        let n = {
                            let n = usize_from(addr::heap(i + 1));
                            Arity::try_from(n).unwrap()
                        };
                        let v =
                            usize_from(addr::heap(i + 2)) as insn::addr::Raw;
                        let c =
                            usize_from(addr::heap(i + 3)) as insn::addr::Raw;
                        let l =
                            usize_from(addr::heap(i + 4)) as insn::addr::Raw;
                        let s =
                            usize_from(addr::heap(i + 5)) as insn::addr::Raw;
                        swo::term(n, v, c, l, s)
                    }
                    (name, 2) if name == constant => {
                        let n = {
                            let n = usize_from(addr::heap(i + 1));
                            Arity::try_from(n).unwrap()
                        };
                        let addrs = addrs_from(addr::heap(i + 2));
                        assert!(!addrs.is_empty());
                        let mut table = Table::new();
                        for addr in addrs.into_iter() {
                            let (pi, i) = str_from(addr);
                            // hyphen.
                            let minus = con::Atom::try_from("-").unwrap();
                            assert!((pi.name(), *pi.arity()) == (minus, 2));
                            let c = con_from(addr::heap(i + 1));
                            let l: insn::addr::Raw = {
                                usize_from(addr::heap(i + 2))
                                    .try_into()
                                    .unwrap()
                            };
                            table.insert(c, l);
                        }
                        let table = cons.mk(&table) as insn::Raw;
                        swo::cons(n, table)
                    }
                    (name, 2) if name == structure => {
                        let n = {
                            let n = usize_from(addr::heap(i + 1));
                            Arity::try_from(n).unwrap()
                        };
                        let addrs = addrs_from(addr::heap(i + 2));
                        assert!(!addrs.is_empty());
                        let mut table = Table::new();
                        for addr in addrs.into_iter() {
                            let (pi, i) = str_from(addr);
                            // hyphen.
                            let minus = con::Atom::try_from("-").unwrap();
                            assert!((pi.name(), *pi.arity()) == (minus, 2));
                            let pi = pi_from(addr::heap(i + 1));
                            let l: insn::addr::Raw = {
                                usize_from(addr::heap(i + 2))
                                    .try_into()
                                    .unwrap()
                            };
                            table.insert(pi, l);
                        }
                        let table = strs.mk(&table) as insn::Raw;
                        swo::strs(n, table)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            (name, 1) if name == cut => {
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                let (pi, idx) = match cell.tag() {
                    cell::Con => {
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, None)
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        (pi, Some(i))
                    }
                    _ => unreachable!(),
                };
                let insn = match (pi.name(), *pi.arity()) {
                    (name, 0) if name == block => cut::block(),
                    (name, 0) if name == neck => cut::neck(),
                    (name, 1) if name == get => {
                        let i = idx.unwrap();
                        let v = rg_from(addr::heap(i + 1));
                        cut::get(v)
                    }
                    (name, 1) if name == set => {
                        let i = idx.unwrap();
                        let v = rg_from(addr::heap(i + 1));
                        cut::set(v)
                    }
                    (name, 1) if name == down => {
                        let i = idx.unwrap();
                        let v = rg_from(addr::heap(i + 1));
                        cut::down(v)
                    }
                    _ => unreachable!(),
                };
                Insn::from(insn)
            }
            _ => unreachable!(),
        };
        code.push(insn)
    }
    mchn.strgs.cons = cons;
    mchn.strgs.strs = strs;
    let p = mchn.code.len();
    if p + code.len() >= insn::addr::MAX as usize {
        return resource_err(mchn, "code");
    }
    let p = p as insn::addr::Raw;
    {
        let mut p = p;
        log::info!("{:?}", P(&*mchn, pi));
        code.iter().copied().for_each(|insn| {
            log::info!("{} {:?}", p, P(&*mchn, insn));
            p += 1
        });
    }
    mchn.code.append(&mut code);
    if mchn.pi_pa.insert(pi, pa::compiled(pi.arity() as _, p)).is_some() {
        log::info!("{} {:?}", p, P(&*mchn, pi));
    }
    mchn.gc_code();
    None
}

pub(super) fn disassemble(mchn: &mut Machine) -> Option<Pa> {
    use super::Function;
    use crate::constants::{MakeAtom, MakeInt};

    // let pi = ("$pdb_disassemble", 2);
    // let call = mchn.mk_atom("call").unwrap();
    let nil = con::Atom::try_from("[]").unwrap();
    let con_from = |a0: Addr| -> con::Con {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Con);
        unsafe { con::from_raw(cell.value()) }
    };
    let str_from = |a0: Addr| -> (Pi, usize) {
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        assert_eq!(cell.tag(), cell::Str);
        let i = cell.value() as usize;
        let cell = mchn.heap[i];
        debug_assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        debug_assert_eq!(c.tag(), con::Atom);
        let pi = unsafe { con::pi::from_raw(c.value()) };
        (pi, i)
    };
    let int_from = |a0: Addr| -> con::Int {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Int);
        unsafe { con::int::from_raw(c.value()) }
    };
    let atom_from = |a0: Addr| -> con::Atom {
        let c = con_from(a0);
        assert_eq!(c.tag(), con::Atom);
        unsafe { con::atom::from_raw(c.value()) }
    };
    let usize_from = |a0: Addr| -> usize {
        let int = int_from(a0);
        match int.get_tiny() {
            Some(int) => {
                assert!(int >= 0);
                int as usize
            }
            None => {
                let int = mchn.get_int(&int).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    // let addrs_from = |a0: Addr| -> Vec<Addr> {
    //     let mut a = mchn.deref(a0);
    //     let mut addrs = Vec::new();
    //     loop {
    //         let cell = *mchn.store(a);
    //         match cell.tag() {
    //             cell::Con => {
    //                 let c = unsafe { con::from_raw(cell.value()) };
    //                 assert_eq!(c.tag(), con::Atom);
    //                 let atom = unsafe {
    //                     con::atom::from_raw(c.value())
    //                 };
    //                 assert_eq!(atom.get_tiny().unwrap(), "[]");
    //                 break;
    //             }
    //             cell::Lis => {
    //                 let i = cell.value() as usize;
    //                 addrs.push(mchn.deref(addr::heap(i)));
    //                 a = mchn.deref(addr::heap(i + 1))
    //             }
    //             _ => unreachable!(),
    //         }
    //     }
    //     addrs
    // };
    let pi_from = |a0: Addr| -> Pi {
        let (pi, i) = str_from(a0);
        let slash = con::Atom::try_from("/").unwrap();
        assert!((pi.name(), *pi.arity()) == (slash, 2));
        let name = atom_from(addr::heap(i + 1));
        let arity = usize_from(addr::heap(i + 2));
        let arity = Arity::try_from(arity).unwrap();
        Pi::from((name, arity))
    };
    // let rg_from = |a0: Addr| -> Rg {
    //     let (pi, i) = str_from(a0);
    //     let n = usize_from(addr::heap(i + 1));
    //     match (pi.name().get_tiny().unwrap(), *pi.arity()) {
    //         ("x", 1) => rg::x(n),
    //         ("y", 1) => rg::y(n),
    //         _ => unreachable!(),
    //     }
    // };
    let build = |mchn: &mut Machine, name: &_, args: &[_]| -> Cell {
        let is_lis = (name, args.len()) == (".", 2);
        let name = mchn.mk_atom(name).unwrap();
        let arity = Arity::try_from(args.len()).unwrap();
        if *arity == 0 {
            let c = con::from_atom(name);
            cell::from_con(c)
        } else {
            if is_lis {
                let h = mchn.h;
                let cell = cell::from_lis(h);
                let list = {
                    let c = con::from_atom(nil);
                    cell::from_con(c)
                };
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                cell
            } else {
                let pi = Pi::from((name, arity));
                let h = mchn.h;
                let cell = cell::from_str(h + 1);
                mchn.heap.extend_from_slice(&[cell, cell::from_pi(pi)]);
                mchn.h += 2;
                mchn.heap.extend_from_slice(args);
                mchn.h += *arity as usize;
                cell
            }
        }
    };
    let build_rg = |mchn: &mut Machine, v: Rg| -> Cell {
        let name = match v.tag() {
            rg::X => "x",
            rg::Y => "y",
        };
        let idx = v.value() as isize;
        let int = con::Int::try_from(idx).unwrap();
        let c = con::from_int(int);
        let cell = cell::from_con(c);
        build(mchn, name, &[cell])
    };
    let build_pi = |mchn: &mut Machine, pi: Pi| -> Cell {
        let cell0 = {
            let name = pi.name();
            let c = con::from_atom(name);
            cell::from_con(c)
        };
        let cell1 = {
            let arity = *pi.arity() as isize;
            let int = con::Int::try_from(arity).unwrap();
            let c = con::from_int(int);
            cell::from_con(c)
        };
        build(mchn, "/", &[cell0, cell1])
    };
    // let build_fn = |mchn: &mut Machine, f: super::Function| -> Cell {
    //     let name = mchn.mk_atom(&*alloc::format!("{:?}", f)).unwrap();
    //     let cell0 = cell::from_con(con::from_atom(name));
    //     build(mchn, "$", &[cell0])
    // };
    // let build_pa = |mchn: &mut Machine, pa: Pa| -> Cell {
    //     match pa.tag() {
    //         pa::Runtime => {
    //             let pi = unsafe {
    //                 let value = pa.value() as cell::Raw;
    //                 con::pi::from_raw(value)
    //             };
    //             build_pi(mchn, pi)
    //         }
    //         pa::Function => {
    //             let value = (pa.value() >> arity::BITS) as u16;
    //             let f = unsafe { mem::transmute::<u16, Function>(value) };
    //             build_fn(mchn, f)
    //         }
    //         pa::Compiled => {
    //             let p2 = (pa.value() >> arity::BITS) as usize;
    //             let p = p2 as isize - (p0 + p1) as isize;
    //             let int = con::Int::try_from(p).unwrap();
    //             let c = con::from_int(int);
    //             cell::from_con(c)
    //         }
    //     }
    // };
    let pi = pi_from(addr::reg(0));
    let function =
        |mchn: &mut Machine, f: super::Function, arity: crate::Arity| -> Cell {
            let cell0 = {
                // let value = (pa.value() >> arity::BITS) as u16;
                // let f = unsafe { mem::transmute::<u16, Function>(value) };
                let name = mchn.mk_atom(&*alloc::format!("{:?}", f)).unwrap();
                let cell0 = cell::from_con(con::from_atom(name));
                let arity = *arity as isize;
                let int1 = mchn.mk_int(arity).unwrap();
                let c1 = con::from_int(int1);
                let cell1 = cell::from_con(c1);
                build(mchn, "$", &[cell0, cell1])
            };
            let cell1 = build(mchn, "execute", &[cell0]);
            let cell = build(mchn, "control", &[cell1]);
            let mut list = cell::from_con(con::from_atom(nil));
            for cell in [cell] {
                let h = mchn.h;
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
            list
        };
    let compiled = |mchn: &mut Machine, p0| -> Cell {
        let mut code = Vec::new();
        let mut exit = 0;
        for insn in mchn.code[p0..].iter().copied() {
            code.push(insn);
            match insn.tag() {
                insn::Ctl if exit == 0 => {
                    let insn = unsafe { ctl::from_raw(insn.value()) };
                    match insn.tag() {
                        ctl::Execute | ctl::Return | ctl::Proceed => break,
                        _ => (),
                    }
                }
                insn::Chc => {
                    let insn = unsafe { chc::from_raw(insn.value()) };
                    match insn.tag() {
                        chc::TryMeElse => exit += 1,
                        chc::TrustMe => exit -= 1,
                        _ => (),
                    }
                }
                _ => (),
            }
        }
        let mut list = cell::from_con(con::from_atom(nil));
        let mut cells = Vec::with_capacity(code.len() * 2);
        for (p1, insn) in code.into_iter().enumerate().rev() {
            let cell = match insn.tag() {
                insn::Put => {
                    let insn = unsafe { put::from_raw(insn.value()) };
                    let mut data = insn.value();
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    let cell1 = build_rg(mchn, rg::x(i));
                    let cell0 = match insn.tag() {
                        put::Variable => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "variable", &[cell0])
                        }
                        put::Value => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "value", &[cell0])
                        }
                        put::UnsafeValue => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "unsafe_value", &[cell0])
                        }
                        put::Structure => {
                            debug_assert_eq!(data >> con::BITS, 0);
                            // let pi = unsafe {
                            //     con::pi::from_raw(data as cell::Raw)
                            // };
                            let pi = unsafe {
                                let value = data & ((1 << con::BITS) - 1);
                                con::pi::from_raw(value as cell::Raw)
                            };
                            let cell0 = build_pi(mchn, pi);
                            build(mchn, "structure", &[cell0])
                        }
                        put::List => build(mchn, "list", &[]),
                        put::Constant => {
                            debug_assert_eq!(data >> con::BITS, 0);
                            // let c = unsafe {
                            //     con::from_raw(data as cell::Raw)
                            // };
                            let c = unsafe {
                                let value = data & ((1 << con::BITS) - 1);
                                con::from_raw(value as cell::Raw)
                            };
                            let cell0 = cell::from_con(c);
                            build(mchn, "constant", &[cell0])
                        }
                    };
                    build(mchn, "put", &[cell0, cell1])
                }
                insn::Get => {
                    let insn = unsafe { get::from_raw(insn.value()) };
                    let mut data = insn.value();
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    let cell1 = build_rg(mchn, rg::x(i));
                    let cell0 = match insn.tag() {
                        get::Variable => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "variable", &[cell0])
                        }
                        get::Value => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "value", &[cell0])
                        }
                        get::Structure => {
                            debug_assert_eq!(data >> con::BITS, 0);
                            // let pi = unsafe {
                            //     con::pi::from_raw(data as cell::Raw)
                            // };
                            let pi = unsafe {
                                let value = data & ((1 << con::BITS) - 1);
                                con::pi::from_raw(value as cell::Raw)
                            };
                            let cell0 = build_pi(mchn, pi);
                            build(mchn, "structure", &[cell0])
                        }
                        get::List => build(mchn, "list", &[]),
                        get::Constant => {
                            debug_assert_eq!(data >> con::BITS, 0);
                            // let c = unsafe {
                            //     con::from_raw(data as cell::Raw)
                            // };
                            let c = unsafe {
                                let value = data & ((1 << con::BITS) - 1);
                                con::from_raw(value as cell::Raw)
                            };
                            let cell0 = cell::from_con(c);
                            build(mchn, "constant", &[cell0])
                        }
                    };
                    build(mchn, "get", &[cell0, cell1])
                }
                insn::Set => {
                    let insn = unsafe { set::from_raw(insn.value()) };
                    let data = insn.value();
                    let cell0 = match insn.tag() {
                        set::Variable => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "variable", &[cell0])
                        }
                        set::Value => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "value", &[cell0])
                        }
                        set::LocalValue => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "local_value", &[cell0])
                        }
                        set::Constant => {
                            debug_assert_eq!(data >> con::BITS, 0);
                            // let c = unsafe {
                            //     con::from_raw(data as cell::Raw)
                            // };
                            let c = unsafe {
                                let value = data & ((1 << con::BITS) - 1);
                                con::from_raw(value as cell::Raw)
                            };
                            let cell0 = cell::from_con(c);
                            build(mchn, "constant", &[cell0])
                        }
                        set::Void => {
                            debug_assert_eq!(data >> arity::BITS, 0);
                            let n = (data & ((1 << arity::BITS) - 1)) as usize;
                            let n = Arity::try_from(n).unwrap();
                            let int = con::Int::try_from(*n as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "void", &[cell0])
                        }
                    };
                    build(mchn, "set", &[cell0])
                }
                insn::Uni => {
                    let insn = unsafe { uni::from_raw(insn.value()) };
                    let data = insn.value();
                    let cell0 = match insn.tag() {
                        uni::Variable => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "variable", &[cell0])
                        }
                        uni::Value => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "value", &[cell0])
                        }
                        uni::LocalValue => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "local_value", &[cell0])
                        }
                        uni::Constant => {
                            debug_assert_eq!(data >> con::BITS, 0);
                            // let c = unsafe {
                            //     con::from_raw(data as cell::Raw)
                            // };
                            let c = unsafe {
                                let value = data & ((1 << con::BITS) - 1);
                                con::from_raw(value as cell::Raw)
                            };
                            let cell0 = cell::from_con(c);
                            build(mchn, "constant", &[cell0])
                        }
                        uni::Void => {
                            debug_assert_eq!(data >> arity::BITS, 0);
                            let n = (data & ((1 << arity::BITS) - 1)) as usize;
                            let n = Arity::try_from(n).unwrap();
                            let int = con::Int::try_from(*n as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "void", &[cell0])
                        }
                    };
                    build(mchn, "unify", &[cell0])
                }
                insn::Ctl => {
                    let insn = unsafe { ctl::from_raw(insn.value()) };
                    let mut data = insn.value();
                    let cell0 = match insn.tag() {
                        ctl::Allocate => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = // unsafe
                            {
                                let value = data & ((1 << rg::BITS) - 1);
                                // rg::from_raw(value as rg::Raw)
                                value as rg::Raw
                            };
                            // let nop = v.value() as usize;
                            let nop = v as usize;
                            let int = con::Int::try_from(nop as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "allocate", &[cell0])
                        }
                        ctl::Deallocate => {
                            debug_assert_eq!(data, 0);
                            build(mchn, "deallocate", &[])
                        }
                        ctl::Call => {
                            let pa = unsafe {
                                let value = data & ((1 << pa::BITS) - 1);
                                pa::from_raw(value)
                            };
                            data >>= pa::BITS;
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = // unsafe
                            {
                                let value = data & ((1 << rg::BITS) - 1);
                                // rg::from_raw(value as rg::Raw)
                                value as rg::Raw
                            };
                            // let nop = v.value() as usize;
                            let nop = v as usize;
                            let arity = pa.arity();
                            let cell0 = match pa.tag() {
                                pa::Runtime => {
                                    let pi = unsafe {
                                        let value = pa.value() as cell::Raw;
                                        con::pi::from_raw(value)
                                    };
                                    build_pi(mchn, pi)
                                }
                                pa::Function => {
                                    let value =
                                        (pa.value() >> arity::BITS) as u16;
                                    let f = unsafe {
                                        mem::transmute::<u16, Function>(value)
                                    };
                                    let name = mchn
                                        .mk_atom(&*alloc::format!("{:?}", f))
                                        .unwrap();
                                    let cell0 =
                                        cell::from_con(con::from_atom(name));
                                    let arity = *arity as isize;
                                    let int1 = mchn.mk_int(arity).unwrap();
                                    let c1 = con::from_int(int1);
                                    let cell1 = cell::from_con(c1);
                                    build(mchn, "$", &[cell0, cell1])
                                }
                                pa::Compiled => {
                                    let p2 =
                                        (pa.value() >> arity::BITS) as usize;
                                    let p = p2 as isize - (p0 + p1) as isize;
                                    let int0 = con::Int::try_from(p).unwrap();
                                    let c0 = con::from_int(int0);
                                    let cell0 = cell::from_con(c0);
                                    let arity = *arity as isize;
                                    let int1 = mchn.mk_int(arity).unwrap();
                                    let c1 = con::from_int(int1);
                                    let cell1 = cell::from_con(c1);
                                    build(mchn, "@", &[cell0, cell1])
                                }
                            };
                            let int = con::Int::try_from(nop as isize).unwrap();
                            let c = con::from_int(int);
                            let cell1 = cell::from_con(c);
                            build(mchn, "call", &[cell0, cell1])
                        }
                        ctl::Execute => {
                            debug_assert_eq!(data >> pa::BITS, 0);
                            let pa = unsafe {
                                let value = data & ((1 << pa::BITS) - 1);
                                pa::from_raw(value)
                            };
                            let arity = pa.arity();
                            let cell0 = match pa.tag() {
                                pa::Runtime => {
                                    let pi = unsafe {
                                        let value = pa.value() as cell::Raw;
                                        con::pi::from_raw(value)
                                    };
                                    build_pi(mchn, pi)
                                }
                                pa::Function => {
                                    let value =
                                        (pa.value() >> arity::BITS) as u16;
                                    let f = unsafe {
                                        mem::transmute::<u16, Function>(value)
                                    };
                                    let name = mchn
                                        .mk_atom(&*alloc::format!("{:?}", f))
                                        .unwrap();
                                    let cell0 =
                                        cell::from_con(con::from_atom(name));
                                    let arity = *arity as isize;
                                    let int1 = mchn.mk_int(arity).unwrap();
                                    let c1 = con::from_int(int1);
                                    let cell1 = cell::from_con(c1);
                                    build(mchn, "$", &[cell0, cell1])
                                }
                                pa::Compiled => {
                                    let p2 =
                                        (pa.value() >> arity::BITS) as usize;
                                    let p = p2 as isize - (p0 + p1) as isize;
                                    let int0 = con::Int::try_from(p).unwrap();
                                    let c0 = con::from_int(int0);
                                    let cell0 = cell::from_con(c0);
                                    let arity = *arity as isize;
                                    let int1 = mchn.mk_int(arity).unwrap();
                                    let c1 = con::from_int(int1);
                                    let cell1 = cell::from_con(c1);
                                    build(mchn, "@", &[cell0, cell1])
                                }
                            };
                            build(mchn, "execute", &[cell0])
                        }
                        ctl::Return => {
                            debug_assert_eq!(data, 0);
                            build(mchn, "return", &[])
                        }
                        ctl::Proceed => {
                            debug_assert_eq!(data, 0);
                            build(mchn, "proceed", &[])
                        }
                    };
                    build(mchn, "control", &[cell0])
                }
                insn::Chc => {
                    let insn = unsafe { chc::from_raw(insn.value()) };
                    let data = insn.value();
                    let cell0 = match insn.tag() {
                        chc::TryMeElse => {
                            debug_assert_eq!(data >> super::addr::BITS, 0);
                            // let l = { data as insn::Raw as usize };
                            let l = {
                                let value =
                                    data & ((1 << super::addr::BITS) - 1);
                                value as insn::Raw as usize
                            };
                            let int = con::Int::try_from(l as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "try_me_else", &[cell0])
                        }
                        chc::RetryMeElse => {
                            debug_assert_eq!(data >> super::addr::BITS, 0);
                            // let l = { data as insn::Raw as usize };
                            let l = {
                                let value =
                                    data & ((1 << super::addr::BITS) - 1);
                                value as insn::Raw as usize
                            };
                            let int = con::Int::try_from(l as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "retry_me_else", &[cell0])
                        }
                        chc::TrustMe => {
                            debug_assert_eq!(data, 0);
                            build(mchn, "trust_me", &[])
                        }
                        chc::Try => {
                            debug_assert_eq!(data >> super::addr::BITS, 0);
                            // let l = { data as insn::Raw as usize };
                            let l = {
                                let value =
                                    data & ((1 << super::addr::BITS) - 1);
                                value as insn::Raw as usize
                            };
                            let int = con::Int::try_from(l as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "try", &[cell0])
                        }
                        chc::Retry => {
                            debug_assert_eq!(data >> super::addr::BITS, 0);
                            // let l = { data as insn::Raw as usize };
                            let l = {
                                let value =
                                    data & ((1 << super::addr::BITS) - 1);
                                value as insn::Raw as usize
                            };
                            let int = con::Int::try_from(l as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "retry", &[cell0])
                        }
                        chc::Trust => {
                            debug_assert_eq!(data >> super::addr::BITS, 0);
                            // let l = { data as insn::Raw as usize };
                            let l = {
                                let value =
                                    data & ((1 << super::addr::BITS) - 1);
                                value as insn::Raw as usize
                            };
                            let int = con::Int::try_from(l as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            build(mchn, "trust", &[cell0])
                        }
                    };
                    build(mchn, "choice", &[cell0])
                }
                insn::SwO => {
                    let insn = unsafe { swo::from_raw(insn.value()) };
                    let mut data = insn.value();
                    let n = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    let cell0 = match insn.tag() {
                        swo::Term => {
                            let v = (data & ((1 << swo::SIZE) - 1)) as usize;
                            data >>= swo::SIZE;
                            let c = (data & ((1 << swo::SIZE) - 1)) as usize;
                            data >>= swo::SIZE;
                            let l = (data & ((1 << swo::SIZE) - 1)) as usize;
                            data >>= swo::SIZE;
                            let s = (data & ((1 << swo::SIZE) - 1)) as usize;
                            data >>= swo::SIZE;
                            debug_assert_eq!(data, 0);
                            let int = con::Int::try_from(n as isize).unwrap();
                            let c0 = con::from_int(int);
                            let cell0 = cell::from_con(c0);
                            let int = con::Int::try_from(v as isize).unwrap();
                            let c1 = con::from_int(int);
                            let cell1 = cell::from_con(c1);
                            let int = con::Int::try_from(c as isize).unwrap();
                            let c2 = con::from_int(int);
                            let cell2 = cell::from_con(c2);
                            let int = con::Int::try_from(l as isize).unwrap();
                            let c3 = con::from_int(int);
                            let cell3 = cell::from_con(c3);
                            let int = con::Int::try_from(s as isize).unwrap();
                            let c4 = con::from_int(int);
                            let cell4 = cell::from_con(c4);
                            build(
                                mchn,
                                "term",
                                &[cell0, cell1, cell2, cell3, cell4],
                            )
                        }
                        swo::Cons => {
                            let int = con::Int::try_from(n as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            let i = {
                                let value = data
                                    & ((1 << (swo::BITS - arity::BITS)) - 1);
                                value as usize
                            };
                            data >>= swo::BITS - arity::BITS;
                            debug_assert_eq!(data, 0);
                            let mut table: Vec<_> = mchn.strgs.cons.values[i]
                                .1
                                .iter()
                                .map(|(&c, &a)| (c, a))
                                .collect();
                            // table.sort_unstable_by_key(|&(c, _)| W(&*self, c));
                            table.sort_unstable_by_key(|&(_, l)| l);
                            let mut cells = Vec::with_capacity(table.len());
                            for (c, l) in table.into_iter() {
                                let cell0 = cell::from_con(c);
                                let int =
                                    con::Int::try_from(l as isize).unwrap();
                                let c = con::from_int(int);
                                let cell1 = cell::from_con(c);
                                let cell = build(mchn, "-", &[cell0, cell1]);
                                cells.push(cell);
                            }
                            let mut list = {
                                let c = con::from_atom(nil);
                                cell::from_con(c)
                            };
                            for cell in cells.into_iter().rev() {
                                let h = mchn.h;
                                mchn.heap.extend_from_slice(&[cell, list]);
                                mchn.h += 2;
                                list = cell::from_lis(h)
                            }
                            build(mchn, "constant", &[cell0, list])
                        }
                        swo::Strs => {
                            let int = con::Int::try_from(n as isize).unwrap();
                            let c = con::from_int(int);
                            let cell0 = cell::from_con(c);
                            let i = {
                                let value = data
                                    & ((1 << (swo::BITS - arity::BITS)) - 1);
                                value as usize
                            };
                            data >>= swo::BITS - arity::BITS;
                            debug_assert_eq!(data, 0);
                            let mut table: Vec<_> = mchn.strgs.strs.values[i]
                                .1
                                .iter()
                                .map(|(&pi, &a)| (pi, a))
                                .collect();
                            // table.sort_unstable_by_key(|&(pi, _)| W(&*self, pi));
                            table.sort_unstable_by_key(|&(_, l)| l);
                            let mut cells = Vec::with_capacity(table.len());
                            for (pi, l) in table.into_iter() {
                                let cell0 = build_pi(mchn, pi);
                                let int =
                                    con::Int::try_from(l as isize).unwrap();
                                let c = con::from_int(int);
                                let cell1 = cell::from_con(c);
                                let cell = build(mchn, "-", &[cell0, cell1]);
                                cells.push(cell);
                            }
                            let mut list = {
                                let c = con::from_atom(nil);
                                cell::from_con(c)
                            };
                            for cell in cells.into_iter().rev() {
                                let h = mchn.h;
                                mchn.heap.extend_from_slice(&[cell, list]);
                                mchn.h += 2;
                                list = cell::from_lis(h)
                            }
                            build(mchn, "structure", &[cell0, list])
                        }
                    };
                    build(mchn, "switch_on", &[cell0])
                }
                insn::Cut => {
                    let insn = unsafe { cut::from_raw(insn.value()) };
                    let data = insn.value();
                    let cell0 = match insn.tag() {
                        cut::Block => {
                            debug_assert_eq!(data, 0);
                            build(mchn, "block", &[])
                        }
                        cut::Neck => {
                            debug_assert_eq!(data, 0);
                            build(mchn, "neck", &[])
                        }
                        cut::Get => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "get", &[cell0])
                        }
                        cut::Set => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "set", &[cell0])
                        }
                        cut::Down => {
                            debug_assert_eq!(data >> rg::BITS, 0);
                            // let v = unsafe { rg::from_raw(data as rg::Raw) };
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                rg::from_raw(value as rg::Raw)
                            };
                            let cell0 = build_rg(mchn, v);
                            build(mchn, "down", &[cell0])
                        }
                    };
                    build(mchn, "cut", &[cell0])
                }
            };
            cells.push(cell);
        }
        for cell in cells.into_iter() {
            let h = mchn.h;
            mchn.heap.extend_from_slice(&[cell, list]);
            mchn.h += 2;
            list = cell::from_lis(h);
        }
        list
    };
    let cell = match (pi.name(), *pi.arity()) {
        // (name, arity) if name == call && arity > 0 => {
        //     mchn.fail = true;
        //     return None;
        // }
        // (name, arity) if name == call && arity > 0 => {
        //     let name = mchn.mk_atom("Call").unwrap();
        //     let cell0 = cell::from_con(con::from_atom(name));
        //     let arity = arity as isize;
        //     let int1 = mchn.mk_int(arity).unwrap();
        //     let c1 = con::from_int(int1);
        //     let cell1 = cell::from_con(c1);
        //     let cell2 = build(mchn, "$", &[cell0, cell1]);
        //     let cell3 = build(mchn, "execute", &[cell2]);
        //     let cell = build(mchn, "control", &[cell3]);
        //     let mut list = cell::from_con(con::from_atom(nil));
        //     for cell in [cell] {
        //         let h = mchn.h;
        //         mchn.heap.extend_from_slice(&[cell, list]);
        //         mchn.h += 2;
        //         list = cell::from_lis(h);
        //     }
        //     list
        // }
        _ => match mchn.predicate_address(&pi) {
            None => {
                mchn.fail = true;
                return None;
            }
            Some(pa) => match pa.tag() {
                pa::Runtime => unreachable!(),
                pa::Function => {
                    let arity = pa.arity();
                    let value = (pa.value() >> arity::BITS) as u16;
                    let f = unsafe { mem::transmute::<u16, Function>(value) };
                    function(mchn, f, arity)
                }
                pa::Compiled => {
                    let p = (pa.value() >> arity::BITS) as usize;
                    compiled(mchn, p)
                }
            },
        },
    };
    mchn.regs[2] = cell;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

pub(super) fn predicates_from_clauses(mchn: &mut Machine) -> Option<Pa> {
    use crate::cgenerator::Clause;

    let addrs_from = |a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Con => {
                    let c = unsafe { con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), con::Atom);
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    a = mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let clauses = addrs_from(addr::reg(0))
        .into_iter()
        .map(|a| mchn.term_from_heap(a))
        .map(|term| Clause::try_from(term).unwrap())
        .collect();
    mchn.compile_predicates_from_clauses(clauses);
    mchn.gc_code();
    None
}
