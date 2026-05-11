// use crate::constants::*;
use crate::{Machine, Pa};
use crate::{addr, cell};

pub(super) fn block(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a0);
    assert_eq!(cell.tag(), cell::Con);
    let c = unsafe { cell::con::from_raw(cell.value()) };
    assert_eq!(c.tag(), cell::con::Atom);
    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
    let name = match atom.get_tiny() {
        Some(name) => name,
        None => &**mchn.get_atom(&atom).unwrap(),
    };
    match name {
        "put" => mchn.put_block(addr::reg(1)),
        "get" => mchn.get_block(addr::reg(1)),
        "clean" => mchn.clean_block(addr::reg(1)),
        _ => unreachable!(),
    }
    None
}

pub(super) fn ball(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a0);
    assert_eq!(cell.tag(), cell::Con);
    let c = unsafe { cell::con::from_raw(cell.value()) };
    assert_eq!(c.tag(), cell::con::Atom);
    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
    let name = match atom.get_tiny() {
        Some(name) => name,
        None => &**mchn.get_atom(&atom).unwrap(),
    };
    match name {
        "put" => mchn.put_ball(addr::reg(1)),
        "get" => mchn.get_ball(addr::reg(1)),
        "erase" => mchn.erase_ball(),
        _ => unreachable!(),
    }
    None
}

pub(super) fn b(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a0);
    assert_eq!(cell.tag(), cell::Con);
    let c = unsafe { cell::con::from_raw(cell.value()) };
    assert_eq!(c.tag(), cell::con::Atom);
    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
    let name = match atom.get_tiny() {
        Some(name) => name,
        None => &**mchn.get_atom(&atom).unwrap(),
    };
    match name {
        "put" => {
            use core::cmp::Ordering;

            let a1 = mchn.deref(addr::reg(1));
            let cell = *mchn.store(a1);
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { cell::con::from_raw(cell.value()) };
            assert_eq!(c.tag(), cell::con::Int);
            let int = unsafe { cell::con::int::from_raw(c.value()) };
            let value = int.get_tiny().unwrap();
            assert!(value >= 0);
            let mut b = value as usize;
            if mchn.b < b {
                log::warn!("to bigger B: {} {}", mchn.b, b);
                b = mchn.b
            }
            assert!(mchn.b >= b);
            if b > 0 {
                let cell = {
                    let b = cell::con::Atom::try_from("B").unwrap();
                    let c = cell::con::from_atom(b);
                    cell::from_con(c)
                };
                assert!(mchn.stack[b - 1] == cell);
            }
            mchn.b = b;
            if mchn.b0 < b {
                log::warn!("to bigger B0: {} {}", mchn.b0, b)
            }
            if mchn.b0 > mchn.b {
                mchn.b0 = mchn.b;
            }
            mchn.hb = {
                let b = mchn.b;
                if b == 0 {
                    0
                } else {
                    let noa = unsafe {
                        let cell = mchn.stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    unsafe {
                        let cell = mchn.stack[b + 1 + noa + 5];
                        debug_assert_eq!(cell.tag(), cell::Ref);
                        let a = addr::from_raw(cell.value());
                        a.value() as usize
                    }
                }
            };
            match mchn.b.cmp(&mchn.e) {
                Ordering::Less => {
                    let e = mchn.e;
                    let nop = unsafe {
                        let cell = mchn.stack[e + 2];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    mchn.stack.truncate(e + 3 + nop)
                }
                Ordering::Greater => {
                    let b = mchn.b;
                    let noa = unsafe {
                        let cell = mchn.stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    mchn.stack.truncate(b + 1 + noa + 7)
                }
                Ordering::Equal => (),
            }
        }
        "get" => {
            let int = cell::con::Int::try_from(mchn.b as isize).unwrap();
            let c = cell::con::from_int(int);
            let cell = cell::from_con(c);
            mchn.regs[2] = cell;
            mchn.unify(addr::reg(1), addr::reg(2));
        }
        _ => unreachable!(),
    }
    None
}
