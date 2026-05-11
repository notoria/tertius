use alloc::vec::Vec;

use self::cell::con;
use crate::constants::*;
use crate::{Arity, Cell};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn reserve(mchn: &mut Machine) -> Option<Pa> {
    let resource_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$istorage_reserve").unwrap();
                let arity = Arity::try_from(1).unwrap();
                Pi::from((name, arity))
            }
        };
        let resource = mchn.mk_atom("memory").unwrap();
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    if mchn.istorage.len() == con::int::tiny::MAX as _ {
        return resource_err(mchn);
    }
    let mut key = mchn.istorage.len();
    loop {
        if !mchn.istorage.contains_key(&(key as isize)) {
            break;
        }
        key -= 1;
    }
    // let mut key = 0;
    // while key < con::int::tiny::MAX {
    //     if !mchn.istorage.contains_key(&(key as isize)) {
    //         break;
    //     }
    //     key += 1;
    // }
    // assert!(key < con::int::tiny::MAX);
    mchn.istorage.insert(key as isize, Vec::new());
    let cell = {
        let int = con::Int::try_from(key as isize).unwrap();
        cell::from_con(con::from_int(int))
    };
    mchn.regs[1] = cell;
    mchn.unify(addr::reg(0), addr::reg(1));
    None
}

pub(super) fn len(mchn: &mut Machine) -> Option<Pa> {
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let a0 = mchn.deref(addr::reg(0));
    let key = {
        let cell0 = *mchn.store(a0);
        assert_eq!(cell0.tag(), cell::Con);
        let c0 = unsafe { con::from_raw(cell0.value()) };
        assert_eq!(c0.tag(), con::Int);
        let int0 = unsafe { con::int::from_raw(c0.value()) };
        let i0 = int0.get_tiny().unwrap();
        assert!(i0 >= 0);
        i0 as isize
    };
    let len = match mchn.istorage.get(&key) {
        Some(storage) => storage.len(),
        None => return fail(mchn), // Existence error?
    };
    let int1 = mchn.mk_int(len as isize).unwrap();
    let c1 = cell::con::from_int(int1);
    let cell1 = cell::from_con(c1);
    mchn.regs[2] = cell1;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

pub(super) fn clear(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let key = {
        let cell = *mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Int);
        let int = unsafe { con::int::from_raw(c.value()) };
        let value = int.get_tiny().unwrap();
        assert!(value >= 0);
        value as isize
    };
    mchn.istorage.get_mut(&key).unwrap().clear();
    None
}

pub(super) fn insert(mchn: &mut Machine) -> Option<Pa> {
    let resource_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$istorage_insert").unwrap();
                let arity = Arity::try_from(3).unwrap();
                Pi::from((name, arity))
            }
        };
        let resource = mchn.mk_atom("memory").unwrap();
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let lshift = |h: usize, cell: Cell| -> Cell {
        match cell.tag() {
            cell::Ref => {
                let a = unsafe { addr::from_raw(cell.value()) };
                debug_assert_eq!(a.tag(), addr::Heap);
                let i = a.value() as usize - h;
                cell::from_ref(addr::heap(i))
            }
            cell::Con => cell,
            cell::Lis => {
                let i = cell.value() as usize - h;
                cell::from_lis(i)
            }
            cell::Str => {
                let i = cell.value() as usize - h;
                cell::from_str(i)
            }
        }
    };
    let a0 = mchn.deref(addr::reg(0));
    let key = {
        let cell0 = *mchn.store(a0);
        assert_eq!(cell0.tag(), cell::Con);
        let c0 = unsafe { con::from_raw(cell0.value()) };
        assert_eq!(c0.tag(), con::Int);
        let int0 = unsafe { con::int::from_raw(c0.value()) };
        let i0 = int0.get_tiny().unwrap();
        assert!(i0 >= 0);
        i0 as isize
    };
    // let len: usize = mchn
    //     .istorage
    //     .iter()
    //     .map(|(_, ccells)| {
    //         2 * ccells.len()
    //             + ccells.iter().map(|(_, cells)| cells.len()).sum::<usize>()
    //     })
    //     .sum();
    let size = {
        let storage = &mchn.istorage[&key];
        2 * storage.len()
        // + storage.iter().map(|(_, cells)| cells.len()).sum::<usize>()
    };
    if mchn.h + size >= addr::MAX {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    if mchn.heap.try_reserve(mchn.heap.len()).is_err() {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    let a1 = mchn.deref(addr::reg(1));
    let idx = {
        let cell1 = *mchn.store(a1);
        assert_eq!(cell1.tag(), cell::Con);
        let c1 = unsafe { con::from_raw(cell1.value()) };
        assert_eq!(c1.tag(), con::Int);
        let int1 = unsafe { con::int::from_raw(c1.value()) };
        match int1.get_tiny() {
            Some(i1) => {
                assert!(i1 >= 0);
                i1 as usize
            }
            None => {
                let int = mchn.get_int(&int1).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    let h = mchn.h;
    let cell2 = mchn.term_copy(true, addr::reg(2));
    // let size = mchn.h - h;
    let cell = lshift(h, cell2);
    let mut cells = Vec::new();
    let storage = mchn.istorage.get_mut(&key).unwrap();
    if cells.try_reserve(mchn.h - h).is_err() || storage.try_reserve(1).is_err()
    {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    mchn.h = h;
    cells.extend(mchn.heap.drain(h..).map(|cell| lshift(h, cell)));
    // storage_size.1 += 2 + mchn.h - h;
    storage.insert(idx, (cell, cells));
    None
}

// FIXME: Finish this.
pub(super) fn remove(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let key = {
        let cell0 = *mchn.store(a0);
        assert_eq!(cell0.tag(), cell::Con);
        let c0 = unsafe { con::from_raw(cell0.value()) };
        assert_eq!(c0.tag(), con::Int);
        let int0 = unsafe { con::int::from_raw(c0.value()) };
        let i0 = int0.get_tiny().unwrap();
        assert!(i0 >= 0);
        i0 as isize
    };
    let a1 = mchn.deref(addr::reg(1));
    let idx = {
        let cell1 = *mchn.store(a1);
        assert_eq!(cell1.tag(), cell::Con);
        let c1 = unsafe { con::from_raw(cell1.value()) };
        assert_eq!(c1.tag(), con::Int);
        let int1 = unsafe { con::int::from_raw(c1.value()) };
        match int1.get_tiny() {
            Some(i1) => {
                assert!(i1 >= 0);
                i1 as usize
            }
            None => {
                let int = mchn.get_int(&int1).unwrap();
                int.to_usize().unwrap()
            }
        }
    };
    let storage = mchn.istorage.get_mut(&key).unwrap();
    storage.remove(idx);
    None
}

// pub(super) fn replace(mchn: &mut Machine) -> Option<Pa> {
//     None
// }

pub(super) fn list(mchn: &mut Machine) -> Option<Pa> {
    enum Type {
        Fifo,
        Lifo,
    }
    let resource_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$istorage_list").unwrap();
                let arity = Arity::try_from(4).unwrap();
                Pi::from((name, arity))
            }
        };
        let resource = mchn.mk_atom("memory").unwrap();
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let rshift = |h: usize, cell: Cell| -> Cell {
        match cell.tag() {
            cell::Ref => {
                let a = unsafe { addr::from_raw(cell.value()) };
                debug_assert_eq!(a.tag(), addr::Heap);
                let i = a.value() as usize + h;
                cell::from_ref(addr::heap(i))
            }
            cell::Con => cell,
            cell::Lis => {
                let i = cell.value() as usize + h;
                cell::from_lis(i)
            }
            cell::Str => {
                let i = cell.value() as usize + h;
                cell::from_str(i)
            }
        }
    };
    let a0 = mchn.deref(addr::reg(0)); // type
    let a1 = mchn.deref(addr::reg(1)); // key
    let a2 = mchn.deref(addr::reg(2));
    let a3 = mchn.deref(addr::reg(3));
    let ty = {
        use crate::debug::P;

        let cell = *mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        match &*P(&*mchn, &atom) {
            "fifo" => Type::Fifo,
            "lifo" => Type::Lifo,
            _ => unreachable!(),
        }
    };
    let key = {
        let cell = *mchn.store(a1);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Int);
        let int = unsafe { con::int::from_raw(c.value()) };
        let value = int.get_tiny().unwrap();
        assert!(value >= 0);
        value as isize
    };
    let len = mchn.istorage[&key].len();
    let size: usize =
        mchn.istorage[&key].iter().map(|(_, cells)| cells.len()).sum();
    if mchn.h + size + 2 * len >= addr::MAX {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    let cell = *mchn.store(a3);
    let a3 = match cell.tag() {
        cell::Ref => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Stack if len > 0 => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    mchn.heap.push(cell::from_ref(a));
                    mchn.h += 1;
                    mchn.unify(a, a3);
                    a
                }
                _ => a3,
            }
        }
        _ => a3,
    };
    let mut cells = Vec::new();
    if cells.try_reserve(len).is_err() {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    if mchn.heap.try_reserve(size + 2 * len).is_err() {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    for (cell, cells0) in mchn.istorage[&key].iter() {
        let size = cells0.len();
        let h = mchn.h;
        mchn.heap.extend(cells0.iter().copied().map(|cell| rshift(h, cell)));
        mchn.h += size;
        cells.push(rshift(h, *cell));
    }
    let mut list = *mchn.store(a3);
    match ty {
        Type::Fifo => {
            for cell in cells.into_iter().rev() {
                let h = mchn.h;
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
        }
        Type::Lifo => {
            for cell in cells.into_iter() {
                let h = mchn.h;
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
        }
    }
    mchn.regs[4] = list;
    mchn.unify(a2, addr::reg(4));
    None
}

pub(super) fn forward(mchn: &mut Machine) -> Option<Pa> {
    let resource_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$istorage_forward").unwrap();
                let arity = Arity::try_from(2).unwrap();
                Pi::from((name, arity))
            }
        };
        let resource = mchn.mk_atom("memory").unwrap();
        let cell = mchn.resource_error(resource, pi);
        Some(mchn.throw(cell))
    };
    let rshift = |h: usize, cell: Cell| -> Cell {
        match cell.tag() {
            cell::Ref => {
                let a = unsafe { addr::from_raw(cell.value()) };
                debug_assert_eq!(a.tag(), addr::Heap);
                let i = a.value() as usize + h;
                cell::from_ref(addr::heap(i))
            }
            cell::Con => cell,
            cell::Lis => {
                let i = cell.value() as usize + h;
                cell::from_lis(i)
            }
            cell::Str => {
                let i = cell.value() as usize + h;
                cell::from_str(i)
            }
        }
    };
    let a0 = mchn.deref(addr::reg(0));
    let a2 = mchn.deref(addr::reg(2));
    let key = {
        let cell = *mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Int);
        let int = unsafe { con::int::from_raw(c.value()) };
        let value = int.get_tiny().unwrap();
        assert!(value >= 0);
        value as isize
    };
    let len = mchn.istorage[&key].len();
    let size: usize =
        mchn.istorage[&key].iter().map(|(_, cells)| cells.len()).sum();
    if mchn.h + size + 2 * len >= addr::MAX {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    let cell = *mchn.store(a2);
    let a2 = match cell.tag() {
        cell::Ref => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Stack if len > 0 => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    mchn.heap.push(cell::from_ref(a));
                    mchn.h += 1;
                    mchn.unify(a, a2);
                    a
                }
                _ => a2,
            }
        }
        _ => a2,
    };
    let mut cells = Vec::new();
    if cells.try_reserve(len).is_err() {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    if mchn.heap.try_reserve(size + 2 * len).is_err() {
        mchn.istorage.remove(&key);
        return resource_err(mchn);
    }
    for (cell, cells0) in mchn.istorage[&key].iter() {
        let size = cells0.len();
        let h = mchn.h;
        mchn.heap.extend(cells0.iter().copied().map(|cell| rshift(h, cell)));
        mchn.h += size;
        cells.push(rshift(h, *cell));
    }
    let mut list = *mchn.store(a2);
    for cell in cells.into_iter().rev() {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[3] = list;
    mchn.unify(addr::reg(1), addr::reg(3));
    None
}

pub(super) fn release(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let key = {
        let cell = *mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Int);
        let int = unsafe { con::int::from_raw(c.value()) };
        let value = int.get_tiny().unwrap();
        assert!(value >= 0);
        value as isize
    };
    mchn.istorage.remove(&key);
    None
}
