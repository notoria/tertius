use alloc::vec::Vec;
use core::cmp::Ordering;

use hashbrown::{HashMap, HashSet};

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn cmp(mchn: &Machine, mut a0: Addr, mut a1: Addr) -> Ordering {
    use hashbrown::HashSet;

    fn atom<'a, 'b: 'a>(mchn: &'b Machine, name: &'a con::Atom) -> &'a str {
        match name.get_tiny() {
            Some(name) => name,
            None => mchn.get_atom(name).unwrap(),
        }
    }
    let mut visited = HashSet::new();
    let mut pdl = Vec::new();
    let mut ordering = Ordering::Equal;
    loop {
        'cmp: {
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
                // Ref
                (cell::Ref, cell::Ref) => ordering = a0.cmp(&a1),
                (cell::Ref, _) => ordering = Ordering::Less,
                (_, cell::Ref) => ordering = Ordering::Greater,
                // Con
                (cell::Con, cell::Con) => {
                    let c0 = unsafe { con::from_raw(cell0.value()) };
                    let c1 = unsafe { con::from_raw(cell1.value()) };
                    ordering = P(mchn, c0).cmp(&P(mchn, c1));
                    /*
                    ordering = c0.tag().cmp(&c1.tag());
                    if ordering != Ordering::Equal {
                        break 'cmp;
                    }
                    ordering = match (c0.tag(), c1.tag()) {
                        (con::Flt, con::Flt) => {
                            let flt0 =
                                unsafe { con::flt::from_raw(c0.value()) };
                            let flt1 =
                                unsafe { con::flt::from_raw(c1.value()) };
                            {
                                let flt0 = mchn.get_flt(&flt0).unwrap();
                                let flt1 = mchn.get_flt(&flt1).unwrap();
                                flt0.cmp(flt1)
                            }
                        }
                        (con::Int, con::Int) => {
                            use prolog::Int;

                            let int0 =
                                unsafe { con::int::from_raw(c0.value()) };
                            let int1 =
                                unsafe { con::int::from_raw(c1.value()) };
                            match (int0.get_tiny(), int1.get_tiny()) {
                                (Some(int0), Some(int1)) => int0.cmp(&int1),
                                (Some(int0), None) => {
                                    let int0 = Int::from(int0);
                                    let int1 = mchn.get_int(&int1).unwrap();
                                    int0.cmp(int1)
                                }
                                (None, Some(int1)) => {
                                    let int0 = mchn.get_int(&int0).unwrap();
                                    let int1 = Int::from(int1);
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
                            let atom0 =
                                unsafe { con::atom::from_raw(c0.value()) };
                            let atom1 =
                                unsafe { con::atom::from_raw(c1.value()) };
                            let atom0 = atom(mchn, &atom0);
                            let atom1 = atom(mchn, &atom1);
                            atom0.cmp(atom1)
                        }
                        _ => unreachable!(),
                    };
                    // */
                }
                (cell::Con, cell::Lis | cell::Str) => ordering = Ordering::Less,
                (cell::Lis | cell::Str, cell::Con) => {
                    ordering = Ordering::Greater
                }
                // Structure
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
                    );
                }
                (cell::Lis, cell::Str) => {
                    let i1 = cell1.value() as usize;
                    let cell1 = mchn.heap[i1];
                    debug_assert_eq!(cell1.tag(), cell::Con);
                    let c1 = unsafe { con::from_raw(cell1.value()) };
                    debug_assert_eq!(c1.tag(), con::Atom);
                    let pi1 = unsafe { con::pi::from_raw(c1.value()) };
                    {
                        let (name0, arity0) = (".", 2);
                        let (name1, arity1) = (pi1.name(), *pi1.arity());
                        let name1 = atom(mchn, &name1);
                        ordering = arity0.cmp(&arity1).then(name0.cmp(name1));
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
                        let (name0, arity0) = (pi0.name(), pi0.arity());
                        let (name1, arity1) = (pi1.name(), pi1.arity());
                        let name0 = atom(mchn, &name0);
                        let name1 = atom(mchn, &name1);
                        ordering = arity0.cmp(&arity1).then(name0.cmp(name1));
                    } else {
                        let arity = *pi0.arity() as usize;
                        pdl.extend(
                            (1..arity + 1)
                                .map(|i| {
                                    (addr::heap(i0 + i), addr::heap(i1 + i))
                                })
                                .rev(),
                        )
                    }
                }
                (cell::Str, cell::Lis) => {
                    let i0 = cell0.value() as usize;
                    let cell0 = mchn.heap[i0];
                    debug_assert_eq!(cell0.tag(), cell::Con);
                    let c0 = unsafe { con::from_raw(cell0.value()) };
                    debug_assert_eq!(c0.tag(), con::Atom);
                    let pi0 = unsafe { con::pi::from_raw(c0.value()) };
                    {
                        let (name0, arity0) = (pi0.name(), *pi0.arity());
                        let name0 = atom(mchn, &name0);
                        let (name1, arity1) = (".", 2);
                        ordering = arity0.cmp(&arity1).then(name0.cmp(name1));
                    }
                }
            }
        }
        let Ordering::Equal = ordering else { break };
        (a0, a1) = match pdl.pop() {
            Some((a0, a1)) => (a0, a1),
            None => break,
        }
    }
    ordering
}

pub(super) fn identical(mchn: &mut Machine) -> Option<Pa> {
    mchn.fail = !(cmp(mchn, addr::reg(0), addr::reg(1)) == Ordering::Equal);
    None
}

pub(super) fn not_identical(mchn: &mut Machine) -> Option<Pa> {
    mchn.fail = cmp(mchn, addr::reg(0), addr::reg(1)) == Ordering::Equal;
    None
}

pub(super) fn compare(mchn: &mut Machine) -> Option<Pa> {
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let ordering = cmp(mchn, a1, a2);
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

pub(super) fn variant(mchn: &mut Machine) -> Option<Pa> {
    let (mut a0, mut a1) = (mchn.deref(addr::reg(0)), mchn.deref(addr::reg(1)));
    {
        if a0 == a1 {
            return None;
        };
        let (cell0, cell1) = (*mchn.store(a0), *mchn.store(a1));
        if cell0 == cell1 {
            return None;
        };
        if cell0.tag() == cell::Ref && cell1.tag() == cell::Ref {
            return None;
        }
    }
    let mut variant = true;
    let mut pdl = Vec::new();
    let (mut m0, mut m1) = (HashMap::new(), HashMap::new());
    let mut visited = HashSet::new();
    loop {
        'variant: {
            let (a0, a1) = (mchn.deref(a0), mchn.deref(a1));
            let (cell0, cell1) = (*mchn.store(a0), *mchn.store(a1));
            match (cell0.tag(), cell1.tag()) {
                (cell::Ref, cell::Ref) => {
                    for (m, (a0, a)) in
                        [(&mut m0, (a0, a1)), (&mut m1, (a1, a0))]
                    {
                        if *m.entry(a0).or_insert(a) != a {
                            variant = false;
                            break;
                        }
                    }
                }
                (cell::Con, cell::Con) => {
                    variant = cell0.value() == cell1.value()
                }
                (cell::Lis, cell::Lis) => {
                    let (a2, a3) = if a0 < a1 { (a0, a1) } else { (a1, a0) };
                    if cell0 == cell1 || !visited.insert((a2, a3)) {
                        break 'variant;
                    }
                    let (i0, i1) =
                        (cell0.value() as usize, cell1.value() as usize);
                    let arity = 2;
                    pdl.extend(
                        (0..arity)
                            .map(|i| (addr::heap(i0 + i), addr::heap(i1 + i)))
                            .rev(),
                    );
                }
                (cell::Str, cell::Str) => {
                    let (a2, a3) = if a0 < a1 { (a0, a1) } else { (a1, a0) };
                    if cell0 == cell1 || !visited.insert((a2, a3)) {
                        break 'variant;
                    }
                    let (i0, i1) =
                        (cell0.value() as usize, cell1.value() as usize);
                    let (cell0, cell1) = (mchn.heap[i0], mchn.heap[i1]);
                    debug_assert_eq!(
                        (cell0.tag(), cell1.tag()),
                        (cell::Con, cell::Con)
                    );
                    let (c0, c1) = unsafe {
                        (
                            con::from_raw(cell0.value()),
                            con::from_raw(cell1.value()),
                        )
                    };
                    debug_assert_eq!(
                        (c0.tag(), c1.tag()),
                        (con::Atom, con::Atom)
                    );
                    let (pi0, pi1) = unsafe {
                        (
                            con::pi::from_raw(c0.value()),
                            con::pi::from_raw(c1.value()),
                        )
                    };
                    if pi0 != pi1 {
                        variant = false;
                        break 'variant;
                    }
                    let arity = *pi0.arity() as usize;
                    pdl.extend(
                        (1..arity + 1)
                            .map(|i| (addr::heap(i0 + i), addr::heap(i1 + i)))
                            .rev(),
                    );
                }
                _ => variant = false,
            }
        }
        if !variant {
            break;
        }
        (a0, a1) = match pdl.pop() {
            Some((a0, a1)) => (a0, a1),
            None => break,
        }
    }
    mchn.fail = !variant;
    None
}

// Maybe not possible in Rust.
// TODO: Test this implementation.
// pub(super) fn subsumes(mchn: &mut Machine) -> Option<Pa> {
//     let (mut a0, mut a1) = (mchn.deref(addr::reg(0)), mchn.deref(addr::reg(1)));
//     {
//         if a0 == a1 {
//             return None;
//         };
//         let (cell0, cell1) = (*mchn.store(a0), *mchn.store(a1));
//         if cell0 == cell1 {
//             return None;
//         };
//         // if cell0.tag() == cell::Ref {
//         //     mchn.fail = mchn
//         //         .pre_order_walk(a1, |cell| {
//         //             use core::ops::ControlFlow;
//         //             if cell.tag() == cell::Ref && cell.value() == a0.into_raw()
//         //             {
//         //                 ControlFlow::Break(())
//         //             } else {
//         //                 ControlFlow::Continue(())
//         //             }
//         //         })
//         //         .is_continue();
//         //     return None;
//         // }
//     }
//     let mut subsumes = true;
//     let mut pdl = Vec::new();
//     let mut m = HashMap::new();
//     let mut visited = HashSet::new();
//     // let mut set = HashSet::new();
//     loop {
//         'subsumes: {
//             let (a0, a1) = (mchn.deref(a0), mchn.deref(a1));
//             let (cell0, cell1) = (*mchn.store(a0), *mchn.store(a1));
//             match (cell0.tag(), cell1.tag()) {
//                 (cell::Ref, _) => {
//                     let eq =
//                         |mchn, a0, a1| cmp(mchn, a0, a1) == Ordering::Equal;
//                     let a2 = *m.entry(a0).or_insert(a1);
//                     // match cell1.tag() {
//                     //     cell::Ref | cell::Con => {
//                     //         if !eq(mchn, a2, a1) {
//                     //             subsumes = false;
//                     //         }
//                     //     }
//                     //     cell::Lis | cell::Str => {
//                     //         if !set.contains(&(a2, a1)) && !eq(mchn, a2, a1) {
//                     //             subsumes = false;
//                     //         }
//                     //         if a2 != a1 {
//                     //             set.insert((a2, a1));
//                     //         }
//                     //     }
//                     // }
//                     subsumes = eq(mchn, a2, a1);
//                     if !subsumes {
//                         break 'subsumes;
//                     }
//                     subsumes &= a2 == a0
//                         || mchn
//                             .pre_order_walk(a2, |cell| {
//                                 use core::ops::ControlFlow;
//                                 if cell.tag() == cell::Ref
//                                     && cell.value() == a0.into_raw()
//                                 {
//                                     ControlFlow::Break(())
//                                 } else {
//                                     ControlFlow::Continue(())
//                                 }
//                             })
//                             .is_continue();
//                     if !subsumes {
//                         break 'subsumes;
//                     }
//                     {
//                         for (a0, a1) in m.iter() {
//                             if a0 == a1 {
//                                 continue;
//                             }
//                             match m.get(a1) {
//                                 Some(a2) => {
//                                     if a1 != a2 {
//                                         subsumes = false;
//                                         break;
//                                     }
//                                 }
//                                 None => (),
//                             }
//                         }
//                         // let f = |a: Addr| -> Addr {
//                         //     match m.get(&a) {
//                         //         Some(&a) => a,
//                         //         _ => a,
//                         //     }
//                         // };
//                         // for &a0 in m.keys() {
//                         //     if f(a0) == a0 {
//                         //         continue;
//                         //     }
//                         //     let (_, mu) = {
//                         //         let a = a0;
//                         //         let (mut power, mut lambda) = (1, 1);
//                         //         let mut tortoise = a;
//                         //         let mut hare = f(a);
//                         //         while tortoise != hare {
//                         //             if power == lambda {
//                         //                 tortoise = hare;
//                         //                 power *= 2;
//                         //                 lambda = 0;
//                         //             }
//                         //             hare = f(hare);
//                         //             lambda += 1;
//                         //         }
//                         //         tortoise = a;
//                         //         hare = a;
//                         //         for _ in 0..lambda {
//                         //             hare = f(hare);
//                         //         }
//                         //         let mut mu = 0;
//                         //         while tortoise != hare {
//                         //             tortoise = f(tortoise);
//                         //             hare = f(hare);
//                         //             mu += 1;
//                         //         }
//                         //         (lambda, mu)
//                         //     };
//                         //     let mut a = a0;
//                         //     for _ in 0..mu {
//                         //         a = f(a)
//                         //     }
//                         //     if a == a0 {
//                         //         subsumes = false;
//                         //         break;
//                         //     }
//                         // }
//                     }
//                 }
//                 (cell::Con, cell::Con) => {
//                     subsumes = cell0.value() == cell1.value()
//                 }
//                 (cell::Lis, cell::Lis) => {
//                     if cell0 == cell1 || !visited.insert((a0, a1)) {
//                         break 'subsumes;
//                     }
//                     let (i0, i1) =
//                         (cell0.value() as usize, cell1.value() as usize);
//                     let arity = 2;
//                     pdl.extend(
//                         (0..arity)
//                             .map(|i| (addr::heap(i0 + i), addr::heap(i1 + i)))
//                             .rev(),
//                     );
//                 }
//                 (cell::Str, cell::Str) => {
//                     if cell0 == cell1 || !visited.insert((a0, a1)) {
//                         break 'subsumes;
//                     }
//                     let (i0, i1) =
//                         (cell0.value() as usize, cell1.value() as usize);
//                     let (cell0, cell1) = (mchn.heap[i0], mchn.heap[i1]);
//                     debug_assert_eq!(
//                         (cell0.tag(), cell1.tag()),
//                         (cell::Con, cell::Con)
//                     );
//                     let (c0, c1) = unsafe {
//                         (
//                             con::from_raw(cell0.value()),
//                             con::from_raw(cell1.value()),
//                         )
//                     };
//                     debug_assert_eq!(
//                         (c0.tag(), c1.tag()),
//                         (con::Atom, con::Atom)
//                     );
//                     let (pi0, pi1) = unsafe {
//                         (
//                             con::pi::from_raw(c0.value()),
//                             con::pi::from_raw(c1.value()),
//                         )
//                     };
//                     if pi0 != pi1 {
//                         subsumes = false;
//                         break 'subsumes;
//                     }
//                     let arity = *pi0.arity() as usize;
//                     pdl.extend(
//                         (1..arity + 1)
//                             .map(|i| (addr::heap(i0 + i), addr::heap(i1 + i)))
//                             .rev(),
//                     );
//                 }
//                 _ => subsumes = false,
//             }
//         }
//         if !subsumes {
//             break;
//         }
//         (a0, a1) = match pdl.pop() {
//             Some((a0, a1)) => (a0, a1),
//             None => break,
//         }
//     }
//     mchn.fail = !subsumes;
//     None
// }

pub(super) fn sort(mchn: &mut Machine) -> Option<Pa> {
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$sort").unwrap();
                let arity = Arity::try_from(3).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (rev, dedup) = {
        let cell = *mchn.store(a0);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        // match text {
        //     "@<" | "@=<" | "@>=" | "@>" => (),
        //     _ => unreachable!(),
        // }
        // (!s.contains('<'), !s.contains('='))
        match text {
            "@<" => (false, true),
            "@=<" => (false, false),
            "@>=" => (true, false),
            "@>" => (true, true),
            _ => unreachable!(),
        }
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
    let (mut addrs, tail) = addrs_from(a1);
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
    '_tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            return instantiation_err(mchn);
        }
    }
    let cmp = |a0, a| cmp(mchn, a0, a);
    addrs.sort_unstable_by(|&a0: &_, &a1: &_| cmp(a0, a1).then(a0.cmp(&a1)));
    if dedup {
        addrs.dedup_by(|&mut a0, &mut a1| cmp(a0, a1) == Ordering::Equal)
    }
    if rev {
        addrs.reverse();
    }
    let reserve = mchn.regs.len() + 2 * addrs.len();
    if mchn.heap.try_reserve(reserve).is_err() {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$sort").unwrap();
                let arity = Arity::try_from(3).unwrap();
                Pi::from((name, arity))
            }
        };
        let name = mchn.mk_atom("memory").unwrap();
        let cell = mchn.resource_error(name, pi);
        return Some(mchn.throw(cell));
    }
    let mut list = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    for a in addrs.into_iter().rev() {
        let cell = *mchn.store(a);
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[3] = list;
    mchn.unify(addr::reg(2), addr::reg(3));
    None
}

pub(super) fn copy(mchn: &mut Machine) -> Option<Pa> {
    let resource_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$copy").unwrap();
                let arity = Arity::try_from(2).unwrap();
                Pi::from((name, arity))
            }
        };
        let name = mchn.mk_atom("memory").unwrap();
        let cell = mchn.resource_error(name, pi);
        Some(mchn.throw(cell))
    };
    let mut count = 0;
    {
        use core::ops::ControlFlow;

        use either::Either;

        let _ = mchn.pre_order_walk(addr::reg(0), |side| {
            match side {
                Either::Left(_) => (),
                Either::Right((_, arity)) => count += arity,
            }
            ControlFlow::Continue(())
        });
        if mchn.h + 2 * count >= addr::MAX {
            return resource_err(mchn);
        }
        if mchn.heap.try_reserve(2 * count).is_err() {
            return resource_err(mchn);
        }
    }
    let deep = false;
    let cell = mchn.term_copy(deep, addr::reg(0));
    mchn.regs[2] = cell;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

pub(super) fn unique_variables(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let mut refs = Vec::new();
    let cell = *mchn.store(a0);
    match cell.tag() {
        cell::Ref => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Reg => unreachable!(),
                addr::Heap => refs.push(a0),
                addr::Stack => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    mchn.heap.push(cell::from_ref(a));
                    mchn.h += 1;
                    mchn.unify(a, a0);
                    if mchn.fail {
                        return None;
                    }
                    refs.push(a);
                }
            }
        }
        _ => {
            use core::ops::ControlFlow;

            let _ = mchn.post_order_path(a0, |side| {
                use either::Either;

                match side {
                    Either::Left(a) => refs.push(a),
                    Either::Right(_) => (),
                }
                ControlFlow::Continue(())
            });
        }
    }
    let mut list = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    for a in refs.into_iter().rev() {
        let cell = *mchn.store(a);
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[2] = list;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

pub(super) fn single_variables(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let mut refs = Vec::new();
    let cell = *mchn.store(a0);
    match cell.tag() {
        cell::Ref => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Reg => unreachable!(),
                addr::Heap => refs.push(a0),
                addr::Stack => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    mchn.heap.push(cell::from_ref(a));
                    mchn.h += 1;
                    mchn.unify(a, a0);
                    if mchn.fail {
                        return None;
                    }
                    refs.push(a);
                }
            }
        }
        _ => {
            /*
            fn singles(
                mchn: &Machine,
                visited: &mut HashSet<Addr>,
                counts: &mut HashMap<Addr, usize>,
                a0: Addr,
            ) {
                let ss = |start, size| start..start + size;
                let a = mchn.deref(a0);
                let cell = *mchn.store(a);
                match cell.tag() {
                    cell::Ref => *counts.entry(a).or_insert(0) += 1,
                    cell::Con => (),
                    cell::Lis => {
                        if !visited.insert(a) {
                            return;
                        }
                        let arity = 2;
                        let i = cell.value() as usize;
                        for a in ss(i, arity).map(addr::heap).rev() {
                            singles(mchn, visited, counts, a)
                        }
                        visited.remove(&a);
                    }
                    cell::Str => {
                        if !visited.insert(a) {
                            return;
                        }
                        let i = cell.value() as usize;
                        let cell = mchn.heap[i];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        let pi = unsafe { con::pi::from_raw(c.value()) };
                        let arity = *pi.arity() as usize;
                        for a in ss(i + 1, arity).map(addr::heap).rev() {
                            singles(mchn, visited, counts, a)
                        }
                        visited.remove(&a);
                    }
                }
            }
            let mut counts = HashMap::new();
            singles(mchn, &mut HashSet::new(), &mut counts, a0);
            // */
            //*
            let ss = |start, size| start..start + size;
            let mut counts = HashMap::new();
            let mut visited = HashMap::new();
            let mut stack = Vec::new();
            let mut pdl = Vec::new();
            pdl.push(a0);
            while let Some(a) = pdl.pop() {
                let a = mchn.deref(a);
                let cell = *mchn.store(a);
                match cell.tag() {
                    cell::Ref => {
                        let count = counts.entry(a).or_insert(0);
                        *count += 1;
                        if *count == 1 {
                            refs.push(a);
                        }
                    }
                    cell::Con => (),
                    cell::Lis => {
                        let count = visited.entry(a).or_insert(0);
                        if *count < 2 {
                            *count += 1;
                            let arity = 2;
                            let i = cell.value() as usize;
                            stack.push((arity, a));
                            pdl.extend(ss(i, arity).map(addr::heap).rev())
                        }
                    }
                    cell::Str => {
                        let count = visited.entry(a).or_insert(0);
                        if *count < 2 {
                            *count += 1;
                            let i = cell.value() as usize;
                            let cell = mchn.heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            stack.push((arity, a));
                            pdl.extend(ss(i + 1, arity).map(addr::heap).rev())
                        }
                    }
                }
                while let Some((arity, _)) = stack.last_mut() {
                    if *arity == 0 {
                        let (_, a) = stack.pop().unwrap();
                        let count = visited.get_mut(&a).unwrap();
                        *count -= 1;
                        if *count == 0 {
                            visited.remove(&a);
                        }
                    } else {
                        *arity -= 1;
                        break;
                    }
                }
            }
            // */
            refs.retain(|a| counts[a] == 1);
        } // _ => {
          //     use core::ops::ControlFlow;

          //     let mut counts = HashMap::new();
          //     let _ = mchn.pre_order_walk(a0, |cell| {
          //         let cell::Ref = cell.tag() else {
          //             return ControlFlow::Continue(());
          //         };
          //         let a = unsafe { addr::from_raw(cell.value()) };
          //         let count = counts.entry(a).or_insert(0);
          //         *count += 1;
          //         if *count == 1 {
          //             refs.push(a);
          //         }
          //         ControlFlow::Continue(())
          //     });
          //     refs.retain(|a| counts[a] == 1);
          // }
    }
    let mut list = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    for a in refs.into_iter().rev() {
        let cell = *mchn.store(a);
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[2] = list;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

pub(super) fn descendants(mchn: &mut Machine) -> Option<Pa> {
    let ss = |start, size| start..start + size;
    let eq = |a0, a1| super::extralogical::cmp(mchn, a0, a1) == Ordering::Equal;
    let mut visited = HashSet::new();
    let mut addrs = Vec::new();
    let a0 = mchn.deref(addr::reg(0));
    let mut pdl = Vec::new();
    let cell = *mchn.store(a0);
    match cell.tag() {
        cell::Ref | cell::Con => (),
        cell::Lis => {
            let i = cell.value() as usize;
            let arity = 2;
            pdl.extend(ss(i, arity).map(addr::heap).rev())
        }
        cell::Str => {
            let i = cell.value() as usize;
            let cell = mchn.heap[i];
            debug_assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            debug_assert_eq!(c.tag(), con::Atom);
            let pi = unsafe { con::pi::from_raw(c.value()) };
            let arity = *pi.arity() as usize;
            pdl.extend(ss(i + 1, arity).map(addr::heap).rev())
        }
    }
    while let Some(a) = pdl.pop() {
        let a = mchn.deref(a);
        if visited.contains(&a) || visited.iter().any(|&z| eq(z, a)) {
            visited.insert(a);
            continue;
        }
        visited.insert(a);
        addrs.push(a);
        let cell = *mchn.store(a);
        match cell.tag() {
            cell::Ref | cell::Con => (),
            cell::Lis => {
                let i = cell.value() as usize;
                let arity = 2;
                pdl.extend(ss(i, arity).map(addr::heap).rev())
            }
            cell::Str => {
                let i = cell.value() as usize;
                let cell = mchn.heap[i];
                debug_assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                let arity = *pi.arity() as usize;
                pdl.extend(ss(i + 1, arity).map(addr::heap).rev())
            }
        }
    }
    let mut list = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    for a in addrs.into_iter().rev() {
        let cell = *mchn.store(a);
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[2] = list;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

#[allow(clippy::unnecessary_filter_map)]
pub(super) fn uniques(mchn: &mut Machine) -> Option<Pa> {
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$uniques").unwrap();
                let arity = Arity::try_from(2).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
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
    let cmp = |a0, a1| super::extralogical::cmp(mchn, a0, a1);
    let mut sorted = Vec::new();
    let mut visited = HashSet::new();
    let (_, tail) = addrs_from(addr::reg(1));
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
    let (mut addrs, tail) = addrs_from(addr::reg(0));
    '_tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            return instantiation_err(mchn);
        }
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        if atom.get_tiny() != Some("[]") {
            return fail(mchn);
        }
    }
    let len = addrs.len();
    // let addrs: Vec<_> = addrs
    //     .into_iter()
    //     // .filter(|z| visited.contains(z))
    //     .filter_map(|z| {
    //         if visited.contains(&z) {
    //             return None;
    //         }
    //         if let Err(i) = sorted.binary_search_by(|&a| cmp(a, z)) {
    //             sorted.insert(i, z);
    //             visited.insert(z);
    //             Some(z)
    //         } else {
    //             None
    //         }
    //     })
    //     .collect();
    addrs.retain_mut(|&mut z| {
        !visited.contains(&z)
            && match sorted.binary_search_by(|&a| cmp(a, z)) {
                Ok(_) => false,
                Err(i) => {
                    sorted.insert(i, z);
                    visited.insert(z)
                }
            }
    });
    if addrs.len() == len {
        mchn.unify(addr::reg(0), addr::reg(1));
    } else {
        let mut list = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            cell::from_con(cell::con::from_atom(name))
        };
        for a in addrs.into_iter().rev() {
            let cell = *mchn.store(a);
            let h = mchn.h;
            mchn.heap.extend_from_slice(&[cell, list]);
            mchn.h += 2;
            list = cell::from_lis(h);
        }
        mchn.regs[2] = list;
        mchn.unify(addr::reg(1), addr::reg(2));
    }
    None
}

#[allow(clippy::unnecessary_filter_map)]
pub(super) fn singles(mchn: &mut Machine) -> Option<Pa> {
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$singles").unwrap();
                let arity = Arity::try_from(2).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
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
    let cmp = |a0, a1| super::extralogical::cmp(mchn, a0, a1);
    let mut sorted = Vec::new();
    let mut counts = HashMap::new();
    let (_, tail) = addrs_from(addr::reg(1));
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
    let (addrs, tail) = addrs_from(addr::reg(0));
    '_tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            return instantiation_err(mchn);
        }
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        if atom.get_tiny() != Some("[]") {
            return fail(mchn);
        }
    }
    let len = addrs.len();
    let mut addrs: Vec<_> = addrs
        .into_iter()
        .filter_map(|z| {
            if let Some(count) = counts.get_mut(&z) {
                *count += 1;
                return None;
            }
            match sorted.binary_search_by(|&a| cmp(a, z)) {
                Ok(i) => {
                    *counts.get_mut(&sorted[i]).unwrap() += 1;
                    None
                }
                Err(i) => {
                    sorted.insert(i, z);
                    let _option = counts.insert(z, 1);
                    debug_assert_eq!(_option, None);
                    Some(z)
                }
            }
        })
        .collect();
    addrs.retain(|a| counts[a] == 1);
    let addrs = addrs;
    if addrs.len() == len {
        mchn.unify(addr::reg(0), addr::reg(1));
    } else {
        let mut list = {
            let name = cell::con::Atom::try_from("[]").unwrap();
            cell::from_con(cell::con::from_atom(name))
        };
        // for a in addrs.into_iter().filter(|&a| counts[&a] == 1).rev()
        for a in addrs.into_iter().rev() {
            let cell = *mchn.store(a);
            let h = mchn.h;
            mchn.heap.extend_from_slice(&[cell, list]);
            mchn.h += 2;
            list = cell::from_lis(h);
        }
        mchn.regs[2] = list;
        mchn.unify(addr::reg(1), addr::reg(2));
    }
    None
}
