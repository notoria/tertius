use alloc::vec;
use alloc::vec::Vec;
use core::ops::ControlFlow;

use either::Either;
use hashbrown::HashMap;

use self::cell::con;
use crate::{Addr, Cell, Machine};
use crate::{addr, cell};

impl Machine {
    // Cell
    // pub fn term_copy(&mut self, deep: bool, a0: Addr) -> Cell {
    //     use hashbrown::HashSet;

    //     let a = self.deref(a0);
    //     let mut cell = {
    //         let cell = *self.store(a);
    //         match cell.tag() {
    //             cell::Ref => {
    //                 let h = self.h;
    //                 let cell = cell::from_ref(addr::heap(h));
    //                 self.heap.push(cell);
    //                 self.h += 1;
    //                 return cell;
    //             }
    //             cell::Con => return cell,
    //             cell::Lis | cell::Str => {
    //                 if !deep && self.is_ground(a) {
    //                     return cell;
    //                 } else {
    //                     cell::from_ref(a)
    //                 }
    //             }
    //         }
    //     };
    //     let ss = |start, size| start..start + size;
    //     let mut stack = Vec::new();
    //     let mut refs = HashMap::new();
    //     let mut visited = HashSet::new();
    //     let mut strs = HashMap::new();
    //     let mut pdl = vec![a];
    //     let h = self.h;
    //     loop {
    //         match stack.last_mut() {
    //             Some((arity, _)) => {
    //                 if *arity == 0 {
    //                     let h = self.h;
    //                     let (_, a) = stack.pop().unwrap();
    //                     let _cell = *self.store(a);
    //                     let (arity, addrs) = match _cell.tag() {
    //                         cell::Ref | cell::Con => unreachable!(),
    //                         cell::Lis => {
    //                             let i = _cell.value() as usize;
    //                             let arity = 2;
    //                             if !deep
    //                                 && !ss(i, arity).map(addr::heap).any(|a| {
    //                                     let a = self.deref(a);
    //                                     let cell = *self.store(a);
    //                                     match cell.tag() {
    //                                         cell::Ref => true,
    //                                         cell::Con => false,
    //                                         cell::Lis | cell::Str => {
    //                                             strs.contains_key(&a)
    //                                         }
    //                                     }
    //                                 })
    //                             {
    //                                 continue;
    //                             }
    //                             cell = cell::from_lis(h);
    //                             strs.insert(a, cell);
    //                             (arity, ss(i, arity).map(addr::heap))
    //                         }
    //                         cell::Str => {
    //                             let i = _cell.value() as usize;
    //                             let pi = {
    //                                 let _cell = self.heap[i];
    //                                 debug_assert_eq!(_cell.tag(), cell::Con);
    //                                 let c =
    //                                     unsafe { con::from_raw(_cell.value()) };
    //                                 debug_assert_eq!(c.tag(), con::Atom);
    //                                 unsafe { con::pi::from_raw(c.value()) }
    //                             };
    //                             let arity = *pi.arity() as usize;
    //                             if !deep
    //                                 && !ss(i + 1, arity).map(addr::heap).any(
    //                                     |a| {
    //                                         let a = self.deref(a);
    //                                         let cell = *self.store(a);
    //                                         match cell.tag() {
    //                                             cell::Ref => true,
    //                                             cell::Con => false,
    //                                             cell::Lis | cell::Str => {
    //                                                 strs.contains_key(&a)
    //                                             }
    //                                         }
    //                                     },
    //                                 )
    //                             {
    //                                 continue;
    //                             }
    //                             cell = cell::from_str(h + 1);
    //                             strs.insert(a, cell);
    //                             self.heap.extend_from_slice(&[
    //                                 cell,
    //                                 cell::from_pi(pi),
    //                             ]);
    //                             self.h += 2;
    //                             (arity, ss(i + 1, arity).map(addr::heap))
    //                         }
    //                     };
    //                     debug_assert!(self.h + arity < cell::addr::MAX);
    //                     for a in addrs {
    //                         let a = self.deref(a);
    //                         let cell = *self.store(a);
    //                         let cell = match cell.tag() {
    //                             cell::Ref => {
    //                                 let h = self.h;
    //                                 *refs.entry(a).or_insert_with(|| {
    //                                     cell::from_ref(addr::heap(h))
    //                                 })
    //                             }
    //                             cell::Con => cell,
    //                             cell::Lis | cell::Str => match strs.get(&a) {
    //                                 Some(&cell) => cell,
    //                                 None => cell,
    //                             },
    //                         };
    //                         self.heap.push(cell);
    //                         self.h += 1;
    //                     }
    //                     continue;
    //                 } else {
    //                     *arity -= 1
    //                 }
    //             }
    //             None => (),
    //         }
    //         let a = match pdl.pop() {
    //             Some(a) => self.deref(a),
    //             None => break,
    //         };
    //         let _cell = *self.store(a);
    //         match _cell.tag() {
    //             cell::Ref | cell::Con => (),
    //             cell::Lis => {
    //                 if !visited.insert(a) {
    //                     continue;
    //                 }
    //                 let i = _cell.value() as usize;
    //                 let arity = 2;
    //                 stack.push((arity, a));
    //                 pdl.extend(ss(i, arity).map(addr::heap).rev());
    //             }
    //             cell::Str => {
    //                 if !visited.insert(a) {
    //                     continue;
    //                 }
    //                 let i = _cell.value() as usize;
    //                 let pi = {
    //                     let _cell = self.heap[i];
    //                     debug_assert_eq!(_cell.tag(), cell::Con);
    //                     let c = unsafe { con::from_raw(_cell.value()) };
    //                     debug_assert_eq!(c.tag(), con::Atom);
    //                     unsafe { con::pi::from_raw(c.value()) }
    //                 };
    //                 let arity = *pi.arity() as usize;
    //                 stack.push((arity, a));
    //                 pdl.extend(ss(i + 1, arity).map(addr::heap).rev());
    //             }
    //         }
    //     }
    //     self.heap[h..].iter_mut().for_each(|cell| match cell.tag() {
    //         cell::Ref => {
    //             let a = unsafe { addr::from_raw(cell.value()) };
    //             match strs.get(&a).copied() {
    //                 Some(cell0) => *cell = cell0,
    //                 None => (),
    //             }
    //         }
    //         _ => (),
    //     });
    //     // {
    //     //     use crate::debug::P;

    //     //     log::debug!(
    //     //         "copy0: {} {} {:?} {:?}",
    //     //         h,
    //     //         self.heap[h..].len(),
    //     //         P(&*self, &self.heap[h..]),
    //     //         P(&*self, cell)
    //     //     );
    //     // }
    //     cell
    // }

    // Cell
    pub fn term_copy(&mut self, deep: bool, a0: Addr) -> Cell {
        let a = self.deref(a0);
        let mut cell = {
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let h = self.h;
                    let cell = cell::from_ref(addr::heap(h));
                    self.heap.push(cell);
                    self.h += 1;
                    return cell;
                }
                cell::Con => return cell,
                cell::Lis | cell::Str => {
                    if !deep && self.is_ground(a) {
                        return cell;
                    }
                    cell::from_ref(a)
                }
            }
        };
        let ss = |start, size| start..start + size;
        let mut stack = Vec::new();
        let mut refs = HashMap::new();
        let mut pdl = vec![a];
        let h = self.h;
        loop {
            match stack.last_mut() {
                Some((arity, _)) => {
                    if *arity == 0 {
                        let h = self.h;
                        let (_, a) = stack.pop().unwrap();
                        let _cell = *self.store(a);
                        let (arity, addrs) = match _cell.tag() {
                            cell::Ref | cell::Con => unreachable!(),
                            cell::Lis => {
                                let i = _cell.value() as usize;
                                let arity = 2;
                                cell = cell::from_lis(h);
                                refs.insert(a, cell);
                                (arity, ss(i, arity).map(addr::heap))
                            }
                            cell::Str => {
                                let i = _cell.value() as usize;
                                let pi = {
                                    let _cell = self.heap[i];
                                    debug_assert_eq!(_cell.tag(), cell::Con);
                                    let c =
                                        unsafe { con::from_raw(_cell.value()) };
                                    debug_assert_eq!(c.tag(), con::Atom);
                                    unsafe { con::pi::from_raw(c.value()) }
                                };
                                let arity = *pi.arity() as usize;
                                cell = cell::from_str(h + 1);
                                refs.insert(a, cell);
                                self.heap.extend_from_slice(&[
                                    cell,
                                    cell::from_pi(pi),
                                ]);
                                self.h += 2;
                                (arity, ss(i + 1, arity).map(addr::heap))
                            }
                        };
                        debug_assert!(self.h + arity < cell::addr::MAX);
                        for a in addrs {
                            let a = self.deref(a);
                            let _cell = *self.store(a);
                            let cell = match _cell.tag() {
                                cell::Ref => {
                                    let h = self.h;
                                    *refs.entry(a).or_insert_with(|| {
                                        cell::from_ref(addr::heap(h))
                                    })
                                }
                                cell::Con => _cell,
                                cell::Lis | cell::Str => refs[&a],
                            };
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        continue;
                    }
                    *arity -= 1
                }
                None => (),
            }
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            let _cell = *self.store(a);
            match _cell.tag() {
                cell::Ref | cell::Con => (),
                cell::Lis => {
                    let i = _cell.value() as usize;
                    let mut skip = false;
                    refs.entry(a)
                        .and_modify(|_| skip = true)
                        .or_insert_with(|| cell::from_ref(a));
                    if skip || (!deep && self.is_ground(a)) {
                        continue;
                    }
                    let arity = 2;
                    stack.push((arity, a));
                    pdl.extend(ss(i, arity).map(addr::heap).rev());
                }
                cell::Str => {
                    let i = _cell.value() as usize;
                    let mut skip = false;
                    refs.entry(a)
                        .and_modify(|_| skip = true)
                        .or_insert_with(|| cell::from_ref(a));
                    if skip || (!deep && self.is_ground(a)) {
                        continue;
                    }
                    let pi = {
                        let _cell = self.heap[i];
                        debug_assert_eq!(_cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(_cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        unsafe { con::pi::from_raw(c.value()) }
                    };
                    let arity = *pi.arity() as usize;
                    stack.push((arity, a));
                    pdl.extend(ss(i + 1, arity).map(addr::heap).rev());
                }
            }
        }
        self.heap[h..].iter_mut().for_each(|cell| match cell.tag() {
            cell::Ref => {
                let a = unsafe { addr::from_raw(cell.value()) };
                match refs.get(&a).copied() {
                    Some(cell0) => *cell = cell0,
                    None => (),
                }
            }
            _ => (),
        });
        // {
        //     use crate::debug::P;

        //     log::debug!(
        //         "copy: {} {} {:?} {:?}",
        //         h,
        //         self.heap[h..].len(),
        //         P(&*self, &self.heap[h..]),
        //         P(&*self, cell)
        //     );
        // }
        cell
    }

    // bool
    pub fn is_acyclic(&mut self, a0: Addr) -> bool {
        let mut acyclic = true;
        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref | cell::Con => return acyclic,
                cell::Lis | cell::Str => (),
            }
        }
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        assert_eq!(self.h, self.heap.len());
        // post-order coloring from left to right
        {
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            let (mut prev, mut curr) = (root, root);
            // Marking Phase.
            'outer: loop {
                // Ascent
                '_ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if !acyclic {
                        break;
                    }
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            debug_assert_eq!(a.tag(), addr::Heap);
                            let i = a.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                acyclic &= curr == i;
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let next = i;
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Con => break,
                        cell::Lis => {
                            let i = cell.value() as usize;
                            let arity = 2;
                            if acyclic {
                                acyclic = !heap[i..][..arity]
                                    .iter()
                                    .any(cell::is_flagged)
                            }
                            if heap[i..][..arity].iter().all(|cell| {
                                cell::is_flagged(cell) || is_marked(cell)
                            }) {
                                break;
                            }
                            let next = match heap[i..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + j),
                                }) {
                                Some(next) => {
                                    if next == i {
                                        mark(&mut heap[curr]);
                                    }
                                    next
                                }
                                None => break,
                            };
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Str => {
                            let i = cell.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                acyclic = false;
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            if acyclic {
                                acyclic = !heap[i + 1..][..arity]
                                    .iter()
                                    .any(cell::is_flagged)
                            }
                            let next = heap[i + 1..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + 1 + j),
                                })
                                .unwrap_or(i);
                            cell::flag(&mut heap[i]);
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    // Next
                    match heap[prev].tag() {
                        cell::Lis => {
                            if is_marked(&heap[prev]) {
                                unmark(&mut heap[prev]);
                                curr += 1;
                                if acyclic
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    break 'descent;
                                }
                            }
                            curr -= 1
                            // continue 'descent
                        }
                        cell::Str => {
                            let cell = heap[curr];
                            match cell.tag() {
                                cell::Con if adicity(cell) > 0 => {
                                    mark(&mut heap[curr - 1])
                                    // continue 'descent
                                }
                                _ => {
                                    let (i, arity) = heap[..curr]
                                        .iter()
                                        .enumerate()
                                        .rev()
                                        .find_map(|(i, &cell)| {
                                            match cell.tag() {
                                                cell::Con => {
                                                    let arity = adicity(cell);
                                                    if arity > 0 {
                                                        Some((i, arity))
                                                    } else {
                                                        None
                                                    }
                                                }
                                                _ => None,
                                            }
                                        })
                                        .unwrap();
                                    match heap[i + 1..][..arity]
                                        .iter()
                                        .enumerate()
                                        // .skip(curr - i)
                                        .find_map(|(j, cell)| match cell {
                                            _ if !acyclic => None,
                                            cell if cell::is_flagged(cell) => {
                                                None
                                            }
                                            cell if is_marked(cell) => None,
                                            _ => Some(i + 1 + j),
                                        }) {
                                        Some(next) => {
                                            curr = next;
                                            break 'descent;
                                        }
                                        None => {
                                            cell::unflag(&mut heap[i]);
                                            mark(&mut heap[i]);
                                            mark(&mut heap[i - 1]);
                                            curr = i
                                            // continue 'descent
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                    // Descent
                    let hold = cell::hput(&mut heap[prev], curr).unwrap();
                    curr = prev;
                    prev = hold
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(self.h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        {
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            let (mut prev, mut curr) = (root, root);
            // Marking Phase.
            'outer: loop {
                // Ascent
                '_ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            assert_eq!(a.tag(), addr::Heap);
                            let i = a.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let next = i;
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Con => break,
                        cell::Lis => {
                            let i = cell.value() as usize;
                            let arity = 2;
                            if heap[i..][..arity].iter().all(|cell| {
                                cell::is_flagged(cell) || is_marked(cell)
                            }) {
                                break;
                            }
                            let next = match heap[i..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + j),
                                }) {
                                Some(next) => {
                                    if next == i {
                                        mark(&mut heap[curr]);
                                    }
                                    next
                                }
                                None => break,
                            };
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Str => {
                            let i = cell.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let next = heap[i + 1..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + 1 + j),
                                })
                                .unwrap_or(i);
                            cell::flag(&mut heap[i]);
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    // Next
                    match heap[prev].tag() {
                        cell::Lis => {
                            if is_marked(&heap[prev]) {
                                unmark(&mut heap[prev]);
                                curr += 1;
                                if true
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    break 'descent;
                                }
                            }
                            curr -= 1
                            // continue 'descent
                        }
                        cell::Str => {
                            let cell = heap[curr];
                            match cell.tag() {
                                cell::Con if adicity(cell) > 0 => {
                                    mark(&mut heap[curr - 1])
                                    // continue 'descent
                                }
                                _ => {
                                    let (i, arity) = heap[..curr]
                                        .iter()
                                        .enumerate()
                                        .rev()
                                        .find_map(|(i, &cell)| {
                                            match cell.tag() {
                                                cell::Con => {
                                                    let arity = adicity(cell);
                                                    if arity > 0 {
                                                        Some((i, arity))
                                                    } else {
                                                        None
                                                    }
                                                }
                                                _ => None,
                                            }
                                        })
                                        .unwrap();
                                    match heap[i + 1..][..arity]
                                        .iter()
                                        .enumerate()
                                        // .skip(curr - i)
                                        .find_map(|(j, cell)| match cell {
                                            cell if cell::is_flagged(cell) => {
                                                None
                                            }
                                            cell if is_marked(cell) => None,
                                            _ => Some(i + 1 + j),
                                        }) {
                                        Some(next) => {
                                            curr = next;
                                            break 'descent;
                                        }
                                        None => {
                                            cell::unflag(&mut heap[i]);
                                            mark(&mut heap[i]);
                                            mark(&mut heap[i - 1]);
                                            curr = i
                                            // continue 'descent
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                    // Descent
                    let hold = cell::hput(&mut heap[prev], curr).unwrap();
                    curr = prev;
                    prev = hold
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(self.h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        acyclic
    }

    pub fn is_ground(&mut self, a0: Addr) -> bool {
        self.post_order_path(a0, |side| {
            if side.is_left() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .is_continue()
    }

    #[allow(dead_code)]
    // ()
    pub(crate) fn pre_order_walk<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // pre-order walk from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if ctlf.is_continue() {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                        if ctlf.is_break() {
                            break 'ascent;
                        }
                    }
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }

    // pub(crate) fn pre_order_walk<F>(
    //     &mut self,
    //     a0: Addr,
    //     mut f: F,
    // ) -> ControlFlow<(), ()>
    // where
    //     F: FnMut(Cell) -> ControlFlow<(), ()>,
    // {
    //     {
    //         let a0 = self.deref(a0);
    //         let cell = *self.store(a0);
    //         match cell.tag() {
    //             cell::Ref | cell::Con => return f(cell),
    //             cell::Lis | cell::Str => (),
    //         }
    //     }
    //     assert!(self.h == self.heap.len());
    //     let h = self.heap.len();
    //     let mut ctlf = ControlFlow::Continue(());
    //     // Functor arity.
    //     fn adicity(cell: Cell) -> usize {
    //         assert_eq!(cell.tag(), cell::Con);
    //         let c = unsafe { con::from_raw(cell.value()) };
    //         match c.tag() {
    //             con::Flt | con::Int => 0,
    //             con::Atom => {
    //                 let pi = unsafe { con::pi::from_raw(c.value()) };
    //                 *pi.arity() as usize
    //             }
    //         }
    //     }
    //     let heap = self.heap.clone();
    //     // pre-order left right
    //     {
    //         fn mark(cell: &mut Cell) {
    //             cell::mark(cell)
    //         }
    //         fn unmark(cell: &mut Cell) {
    //             cell::unmark(cell)
    //         }
    //         fn is_marked(cell: &Cell) -> bool {
    //             cell::is_marked(cell)
    //         }
    //         // Initial Phase.
    //         let cell = *self.store(a0);
    //         let heap = &mut self.heap;
    //         let root = heap.len();
    //         // heap.extend_from_slice(&[cell, cell::from_ref(addr::heap(root))]);
    //         // let (mut prev, mut curr) = (root + 1, root);
    //         heap.push(cell);
    //         let (mut prev, mut curr) = (root, root);
    //         // Marking Phase.
    //         'outer: loop {
    //             // Ascent
    //             '_ascent: while !cell::is_flagged(&heap[curr]) {
    //                 if ctlf.is_continue() {
    //                     let cell = heap[curr];
    //                     match cell.tag() {
    //                         cell::Ref => {
    //                             let a = unsafe { addr::from_raw(cell.value()) };
    //                             let (addr::Heap, i) = a.into() else {
    //                                 unreachable!()
    //                             };
    //                             if curr == i {
    //                                 ctlf = f(cell);
    //                             }
    //                         }
    //                         cell::Con | cell::Lis | cell::Str => ctlf = f(cell),
    //                     }
    //                 }
    //                 cell::flag(&mut heap[curr]);
    //                 if ctlf.is_break() {
    //                     break;
    //                 }
    //                 let cell = heap[curr];
    //                 match cell.tag() {
    //                     cell::Ref => {
    //                         let a = unsafe { addr::from_raw(cell.value()) };
    //                         let (addr::Heap, i) = a.into() else {
    //                             unreachable!()
    //                         };
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let next = i;
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Con => break,
    //                     cell::Lis => {
    //                         let i = cell.value() as usize;
    //                         let arity = 2;
    //                         // let heap = &mut heap[..root];
    //                         // let len = cmp::min(heap[i + 1..].len(), arity);
    //                         if heap[i..][..arity].iter().all(|cell| {
    //                             cell::is_flagged(cell) || is_marked(cell)
    //                         }) {
    //                             break;
    //                         }
    //                         let next = match heap[i..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + j),
    //                             }) {
    //                             Some(next) => {
    //                                 if next == i {
    //                                     mark(&mut heap[curr]);
    //                                 }
    //                                 next
    //                             }
    //                             None => break,
    //                         };
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Str => {
    //                         let i = cell.value() as usize;
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let cell = heap[i];
    //                         debug_assert_eq!(cell.tag(), cell::Con);
    //                         let c = unsafe { con::from_raw(cell.value()) };
    //                         debug_assert_eq!(c.tag(), con::Atom);
    //                         let pi = unsafe { con::pi::from_raw(c.value()) };
    //                         let arity = *pi.arity() as usize;
    //                         // let heap = &mut heap[..root];
    //                         // let len = cmp::min(heap[i + 1..].len(), arity);
    //                         let next = heap[i + 1..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + 1 + j),
    //                             })
    //                             .unwrap_or(i);
    //                         cell::flag(&mut heap[i]);
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                 }
    //             }
    //             // Descent
    //             'descent: while cell::is_flagged(&heap[curr]) {
    //                 cell::unflag(&mut heap[curr]);
    //                 mark(&mut heap[curr]);
    //                 if curr == root {
    //                     break 'outer;
    //                 }
    //                 // Next
    //                 match heap[prev].tag() {
    //                     cell::Lis => {
    //                         if is_marked(&heap[prev]) {
    //                             unmark(&mut heap[prev]);
    //                             curr += 1;
    //                             if ctlf.is_continue()
    //                                 && !cell::is_flagged(&heap[curr])
    //                                 && !is_marked(&heap[curr])
    //                                 // && curr < root
    //                             {
    //                                 break 'descent;
    //                             }
    //                         }
    //                         curr -= 1
    //                         // continue 'descent
    //                     }
    //                     cell::Str => {
    //                         let cell = heap[curr];
    //                         match cell.tag() {
    //                             cell::Con if adicity(cell) > 0 => {
    //                                 mark(&mut heap[curr - 1])
    //                                 // continue 'descent
    //                             }
    //                             _ => {
    //                                 let (i, arity) = heap[..curr]
    //                                     .iter()
    //                                     .enumerate()
    //                                     .rev()
    //                                     .find_map(|(i, &cell)| {
    //                                         match cell.tag() {
    //                                             cell::Con => {
    //                                                 let arity = adicity(cell);
    //                                                 if adicity(cell) > 0 {
    //                                                     Some((i, arity))
    //                                                 } else {
    //                                                     None
    //                                                 }
    //                                             }
    //                                             _ => None,
    //                                         }
    //                                     })
    //                                     .unwrap();
    //                                 // let heap = &mut heap[..root];
    //                                 // let len =
    //                                 //     cmp::min(heap[i + 1..].len(), arity);
    //                                 match heap[i + 1..][..arity]
    //                                     .iter()
    //                                     .enumerate()
    //                                     // .skip(curr - i)
    //                                     .find_map(|(j, cell)| match cell {
    //                                         _ if ctlf.is_break() => None,
    //                                         cell if cell::is_flagged(cell) => {
    //                                             None
    //                                         }
    //                                         cell if is_marked(cell) => None,
    //                                         _ => Some(i + 1 + j),
    //                                     }) {
    //                                     Some(next) => {
    //                                         curr = next;
    //                                         break 'descent;
    //                                     }
    //                                     None => {
    //                                         cell::unflag(&mut heap[i]);
    //                                         mark(&mut heap[i]);
    //                                         mark(&mut heap[i - 1]);
    //                                         curr = i
    //                                         // continue 'descent
    //                                     }
    //                                 }
    //                             }
    //                         }
    //                     }
    //                     _ => (),
    //                 }
    //                 // Descent
    //                 let hold = cell::hput(&mut heap[prev], curr).unwrap();
    //                 curr = prev;
    //                 prev = hold
    //             }
    //         }
    //         // debug_assert!(heap[root] == cell);
    //         debug_assert_eq!(heap[root].tag(), cell.tag());
    //         debug_assert_eq!(heap[root].value(), cell.value());
    //         self.heap.truncate(h);
    //     }
    //     {
    //         fn mark(cell: &mut Cell) {
    //             cell::unmark(cell)
    //         }
    //         fn unmark(cell: &mut Cell) {
    //             cell::mark(cell)
    //         }
    //         fn is_marked(cell: &Cell) -> bool {
    //             !cell::is_marked(cell)
    //         }
    //         // Initial Phase.
    //         let cell = *self.store(a0);
    //         let heap = &mut self.heap;
    //         let root = heap.len();
    //         // heap.extend_from_slice(&[cell, cell::from_ref(addr::heap(root))]);
    //         // let (mut prev, mut curr) = (root + 1, root);
    //         heap.push(cell);
    //         let (mut prev, mut curr) = (root, root);
    //         // Marking Phase.
    //         'outer: loop {
    //             // Ascent
    //             '_ascent: while !cell::is_flagged(&heap[curr]) {
    //                 cell::flag(&mut heap[curr]);
    //                 let cell = heap[curr];
    //                 match cell.tag() {
    //                     cell::Ref => {
    //                         let a = unsafe { addr::from_raw(cell.value()) };
    //                         let (addr::Heap, i) = a.into() else {
    //                             unreachable!()
    //                         };
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let next = i;
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Con => break,
    //                     cell::Lis => {
    //                         let i = cell.value() as usize;
    //                         let arity = 2;
    //                         if heap[i..][..arity].iter().all(|cell| {
    //                             cell::is_flagged(cell) || is_marked(cell)
    //                         }) {
    //                             break;
    //                         }
    //                         let next = match heap[i..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + j),
    //                             }) {
    //                             Some(next) => {
    //                                 if next == i {
    //                                     mark(&mut heap[curr]);
    //                                 }
    //                                 next
    //                             }
    //                             None => break,
    //                         };
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Str => {
    //                         let i = cell.value() as usize;
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let cell = heap[i];
    //                         debug_assert_eq!(cell.tag(), cell::Con);
    //                         let c = unsafe { con::from_raw(cell.value()) };
    //                         debug_assert_eq!(c.tag(), con::Atom);
    //                         let pi = unsafe { con::pi::from_raw(c.value()) };
    //                         let arity = *pi.arity() as usize;
    //                         let next = heap[i + 1..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + 1 + j),
    //                             })
    //                             .unwrap_or(i);
    //                         cell::flag(&mut heap[i]);
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                 }
    //             }
    //             // Descent
    //             'descent: while cell::is_flagged(&heap[curr]) {
    //                 cell::unflag(&mut heap[curr]);
    //                 mark(&mut heap[curr]);
    //                 if curr == root {
    //                     break 'outer;
    //                 }
    //                 // Next
    //                 match heap[prev].tag() {
    //                     cell::Lis => {
    //                         if is_marked(&heap[prev]) {
    //                             unmark(&mut heap[prev]);
    //                             curr += 1;
    //                             if true
    //                                 && !cell::is_flagged(&heap[curr])
    //                                 && !is_marked(&heap[curr])
    //                             {
    //                                 break 'descent;
    //                             }
    //                         }
    //                         curr -= 1
    //                         // continue 'descent
    //                     }
    //                     cell::Str => {
    //                         let cell = heap[curr];
    //                         match cell.tag() {
    //                             cell::Con if adicity(cell) > 0 => {
    //                                 mark(&mut heap[curr - 1])
    //                                 // continue 'descent
    //                             }
    //                             _ => {
    //                                 let (i, arity) = heap[..curr]
    //                                     .iter()
    //                                     .enumerate()
    //                                     .rev()
    //                                     .find_map(|(i, &cell)| {
    //                                         match cell.tag() {
    //                                             cell::Con => {
    //                                                 let arity = adicity(cell);
    //                                                 if adicity(cell) > 0 {
    //                                                     Some((i, arity))
    //                                                 } else {
    //                                                     None
    //                                                 }
    //                                             }
    //                                             _ => None,
    //                                         }
    //                                     })
    //                                     .unwrap();
    //                                 match heap[i + 1..][..arity]
    //                                     .iter()
    //                                     .enumerate()
    //                                     // .skip(curr - i)
    //                                     .find_map(|(j, cell)| match cell {
    //                                         cell if cell::is_flagged(cell) => {
    //                                             None
    //                                         }
    //                                         cell if is_marked(cell) => None,
    //                                         _ => Some(i + 1 + j),
    //                                     }) {
    //                                     Some(next) => {
    //                                         curr = next;
    //                                         break 'descent;
    //                                     }
    //                                     None => {
    //                                         cell::unflag(&mut heap[i]);
    //                                         mark(&mut heap[i]);
    //                                         mark(&mut heap[i - 1]);
    //                                         curr = i
    //                                         // continue 'descent
    //                                     }
    //                                 }
    //                             }
    //                         }
    //                     }
    //                     _ => (),
    //                 }
    //                 // Descent
    //                 let hold = cell::hput(&mut heap[prev], curr).unwrap();
    //                 curr = prev;
    //                 prev = hold
    //             }
    //         }
    //         // debug_assert!(heap[root] == cell);
    //         debug_assert_eq!(heap[root].tag(), cell.tag());
    //         debug_assert_eq!(heap[root].value(), cell.value());
    //         self.heap.truncate(h);
    //     }
    //     assert!(!self
    //         .heap
    //         .iter()
    //         .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell)));
    //     assert!(
    //         self.heap == heap,
    //         "{} {} {}",
    //         heap.len(),
    //         self.h,
    //         self.heap.len()
    //     );
    //     ctlf
    // }

    #[allow(dead_code)]
    // ()
    pub(crate) fn pre_order_path<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // pre-order coloring from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if ctlf.is_continue() && !is_marked(&heap[curr]) {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                        if ctlf.is_break() {
                            break 'ascent;
                        }
                    }
                    mark(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }

    #[allow(dead_code)]
    // ()
    pub(crate) fn post_order_walk<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // post-order walk from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if ctlf.is_continue() {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                    }
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }

    #[allow(dead_code)]
    // ()
    pub(crate) fn post_order_path<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // post-order coloring from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if ctlf.is_continue() && !is_marked(&heap[curr]) {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                    }
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if true /* ctlf */
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    true /* ctlf */
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }
}
