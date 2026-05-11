use alloc::vec::Vec;
use core::{cmp, mem};
use std::time::Instant;

use insn::Insn;
use insn::{chc, ctl, get, put, set, swo, uni};

use self::cell::con;
use crate::insn::{self, pa, rg};
use crate::storage::Storage;
use crate::types::Table;
use crate::{Cell, Machine, Pi};
use crate::{addr, arity, cell};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct Infos {
    pub(crate) flts: Info,
    pub(crate) ints: Info,
    pub(crate) atoms: Info,
    pub(crate) cons: Info,
    pub(crate) strs: Info,
    pub(crate) heap: Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Info {
    pub min: usize,
    pub(crate) len: usize,
}

impl Default for Info {
    fn default() -> Self {
        let min = 1 << 14;
        let len = 0;
        Self { min, len }
    }
}

impl Machine {
    #[cfg(feature = "native")]
    #[unsafe(no_mangle)]
    extern "sysv64" fn _gc(&mut self, force: bool) {
        self.epilogue();
        self.gc(force);
        self.prologue();
    }

    pub fn gc(&mut self, force: bool) {
        let hlen0 = cmp::max(self.infos.heap.len, self.heap.len());
        if self.infos.heap.min != 0 && self.heap.len() != self.infos.heap.len {
            let len0 = self.infos.heap.len;
            let len = self.heap.len();
            let max = cmp::max(self.infos.heap.min, 2 * len0);
            self.infos.heap.len =
                if force || len >= max {
                    let now = Instant::now();
                    let noa = self.noa as usize;
                    self.regs.iter_mut().enumerate().skip(noa).for_each(
                        |(i, cell)| *cell = cell::from_ref(addr::reg(i)),
                    );
                    self.gc_heap();
                    let dt = now.elapsed().as_secs_f64();
                    let len0 = len;
                    let len = self.heap.len();
                    log::debug!("gc(heap) {}: {} -> {}", dt, len0, len);
                    // log::error!("{:?}", self.regs);
                    // log::error!("{:?}", self.heap);
                    // log::error!("{:?}", self.stack);
                    // log::error!("{:?}", self.trail);
                    // core::process::exit(1);
                    self.heap.len()
                } else {
                    cmp::min(len0, len)
                }
        }
        let hlen = self.heap.len();
        if self.infos.flts.min != 0
            && self.strgs.flts.len() != self.infos.flts.len
        {
            let len0 = self.infos.flts.len;
            let len = self.strgs.flts.len();
            let max = cmp::max(self.infos.flts.min, 2 * len0);
            self.infos.flts.len =
                if (force && (len0 < len || hlen0 > hlen)) || len >= max {
                    let now = Instant::now();
                    let noa = self.noa as usize;
                    self.regs.iter_mut().enumerate().skip(noa).for_each(
                        |(i, cell)| *cell = cell::from_ref(addr::reg(i)),
                    );
                    self.gc_flts();
                    let dt = now.elapsed().as_secs_f64();
                    let len0 = len;
                    let len = self.strgs.flts.len();
                    log::debug!("gc(flt) {}: {} -> {}", dt, len0, len);
                    self.strgs.flts.len()
                } else {
                    cmp::min(len0, len)
                }
        }
        if self.infos.ints.min != 0
            && self.strgs.ints.len() != self.infos.ints.len
        {
            let len0 = self.infos.ints.len;
            let len = self.strgs.ints.len();
            let max = cmp::max(self.infos.ints.min, 2 * len0);
            self.infos.ints.len =
                if (force && (len0 < len || hlen0 > hlen)) || len >= max {
                    let now = Instant::now();
                    let noa = self.noa as usize;
                    self.regs.iter_mut().enumerate().skip(noa).for_each(
                        |(i, cell)| *cell = cell::from_ref(addr::reg(i)),
                    );
                    self.gc_ints();
                    let dt = now.elapsed().as_secs_f64();
                    let len0 = len;
                    let len = self.strgs.ints.len();
                    log::debug!("gc(int) {}: {} -> {}", dt, len0, len);
                    self.strgs.ints.len()
                } else {
                    cmp::min(len0, len)
                }
        }
        if self.infos.atoms.min != 0
            && self.strgs.atoms.len() != self.infos.atoms.len
        {
            let len0 = self.infos.atoms.len;
            let len = self.strgs.atoms.len();
            let max = cmp::max(self.infos.atoms.min, 2 * len0);
            self.infos.atoms.len =
                if (force && (len0 < len || hlen0 > hlen)) || len >= max {
                    let now = Instant::now();
                    let noa = self.noa as usize;
                    self.regs.iter_mut().enumerate().skip(noa).for_each(
                        |(i, cell)| *cell = cell::from_ref(addr::reg(i)),
                    );
                    self.gc_atoms();
                    let dt = now.elapsed().as_secs_f64();
                    let len0 = len;
                    let len = self.strgs.atoms.len();
                    log::debug!("gc(atom) {}: {} -> {}", dt, len0, len);
                    self.strgs.atoms.len()
                } else {
                    cmp::min(len0, len)
                }
        }
    }

    pub(crate) fn gc_heap(&mut self) {
        assert!(self.heap.len() == self.h);
        if self.h == 0 {
            return;
        }
        // Marking phase.
        fn marker(marked: &mut usize, heap: &mut Vec<Cell>, cell: Cell) {
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    match a.tag() {
                        addr::Reg => unreachable!(),
                        addr::Heap => (),
                        addr::Stack => return,
                    }
                }
                cell::Con => return,
                cell::Lis | cell::Str => (),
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
            // pre-order left right
            {
                // Initial Phase.
                let root = heap.len();
                // heap.extend_from_slice(&[cell, cell::from_ref(addr::heap(root))]);
                // let (mut prev, mut curr) = (root + 1, root);
                heap.push(cell);
                let (mut prev, mut curr) = (root, root);
                // Marking Phase.
                'outer: loop {
                    // Ascent
                    '_ascent: while !cell::is_flagged(&heap[curr]) {
                        cell::flag(&mut heap[curr]);
                        cell::mark(&mut heap[curr]);
                        *marked += 1;
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = cell::hget(&cell).unwrap();
                                if cell::is_flagged(&heap[i]) {
                                    break;
                                }
                                if cell::is_marked(&heap[i]) {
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
                                    cell::is_flagged(cell)
                                        || cell::is_marked(cell)
                                }) {
                                    break;
                                }
                                let next = match heap[i..][..arity]
                                    .iter()
                                    .enumerate()
                                    .find_map(|(j, cell)| match cell {
                                        cell if cell::is_flagged(cell) => None,
                                        cell if cell::is_marked(cell) => None,
                                        _ => Some(i + j),
                                    }) {
                                    Some(next) => {
                                        if next == i {
                                            cell::unmark(&mut heap[curr]);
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
                                if cell::is_marked(&heap[i]) {
                                    break;
                                }
                                cell::mark(&mut heap[i - 1]);
                                cell::mark(&mut heap[i]);
                                *marked += 2;
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                let arity = *pi.arity() as usize;
                                let next = heap[i + 1..][..arity]
                                    .iter()
                                    .enumerate()
                                    .find_map(|(j, cell)| match cell {
                                        cell if cell::is_flagged(cell) => None,
                                        cell if cell::is_marked(cell) => None,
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
                        if curr == root {
                            break 'outer;
                        }
                        // Next
                        match heap[prev].tag() {
                            cell::Lis => {
                                if !cell::is_marked(&heap[prev]) {
                                    cell::mark(&mut heap[prev]);
                                    curr += 1;
                                    if true
                                        && !cell::is_flagged(&heap[curr])
                                        && !cell::is_marked(&heap[curr])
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
                                                        let arity =
                                                            adicity(cell);
                                                        if adicity(cell) > 0 {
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
                                                cell if cell::is_flagged(
                                                    cell,
                                                ) =>
                                                {
                                                    None
                                                }
                                                cell if cell::is_marked(
                                                    cell,
                                                ) =>
                                                {
                                                    None
                                                }
                                                _ => Some(i + 1 + j),
                                            }) {
                                            Some(next) => {
                                                curr = next;
                                                break 'descent;
                                            }
                                            None => {
                                                cell::unflag(&mut heap[i]);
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
                *marked -= 1;
                // debug_assert!(heap[root] == cell);
                debug_assert_eq!(heap[root].tag(), cell.tag());
                debug_assert_eq!(heap[root].value(), cell.value());
                heap.pop();
            }
        }
        let mut marked = 0;
        fn mark_envs(
            marked: &mut usize,
            heap: &mut Vec<Cell>,
            stack: &[Cell],
            mut e: usize,
        ) {
            while e != 0 {
                let nop = unsafe {
                    let cell = stack[e + 2];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                for &cell in stack[e + 3..][..nop].iter() {
                    marker(marked, heap, cell);
                }
                e = unsafe {
                    let cell = stack[e];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                }
            }
        }
        let now = Instant::now();
        mark_envs(&mut marked, &mut self.heap, &self.stack, self.e);
        self.regs[..self.noa as usize].iter().for_each(|&cell| {
            marker(&mut marked, &mut self.heap, cell);
        });
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(mark envs+regs) {}", dt);
        fn mark_chps(
            marked: &mut usize,
            heap: &mut Vec<Cell>,
            deleted: &mut usize,
            trail: &mut [Cell],
            mut tr: usize,
            stack: &[Cell],
            mut b: usize,
        ) {
            while b != 0 {
                let noa = unsafe {
                    let cell = stack[b];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                let tr0 = unsafe {
                    let cell = stack[b + 1 + noa + 4];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                // Early Reset.
                trail[tr0..tr].iter_mut().for_each(|cell| {
                    let Some(next) = cell::hget(cell) else { return };
                    if !cell::is_marked(&heap[next]) {
                        heap[next] = *cell;
                        cell::flag(cell);
                        *deleted += 1;
                    }
                });
                tr = tr0;
                debug_assert!(!trail[tr..].iter().any(|cell| {
                    let Some(next) = cell::hget(cell) else { return false };
                    !(cell::is_marked(&heap[next]) || cell::is_flagged(cell))
                }));
                let ce = unsafe {
                    let cell = stack[b + 1 + noa];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                mark_envs(marked, heap, stack, ce);
                for &cell in stack[b + 1..][..noa].iter() {
                    marker(marked, heap, cell);
                }
                b = unsafe {
                    let cell = stack[b + 1 + noa + 2];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                }
            }
            debug_assert_eq!(tr, 0);
        }
        let mut deleted = 0;
        let now = Instant::now();
        mark_chps(
            &mut marked,
            &mut self.heap,
            &mut deleted,
            &mut self.trail,
            self.tr,
            &self.stack,
            self.b,
        );
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(mark chps+envs) {}", dt);
        debug_assert!(!self.trail.iter().any(|cell| {
            let Some(next) = cell::hget(cell) else { return false };
            !(cell::is_marked(&self.heap[next]) || cell::is_flagged(cell))
        }));
        debug_assert_eq!(
            self.trail.iter().copied().filter(cell::is_flagged).count(),
            deleted
        );
        // Shorten reference chain.
        fn chain(heap: &mut [Cell], trail: &[Cell]) {
            trail
                .iter()
                .copied()
                .map(|cell| {
                    debug_assert_eq!(cell.tag(), cell::Ref);
                    unsafe { addr::from_raw(cell.value()) }
                })
                .for_each(|a| {
                    let (addr::Heap, i) = a.into() else { return };
                    cell::flag(&mut heap[i])
                });
            let mut len = 0;
            for i0 in (0..heap.len()).rev() {
                if cell::is_marked(&heap[i0]) {
                    let mut i = i0;
                    while !cell::is_flagged(&heap[i])
                    // loop
                    {
                        let _cell = heap[i];
                        match _cell.tag() {
                            cell::Ref => {
                                let a =
                                    unsafe { addr::from_raw(_cell.value()) };
                                let j = match a.into() {
                                    (addr::Heap, i) => i,
                                    _ => unreachable!(),
                                };
                                if i == j {
                                    break;
                                }
                                if cell::is_flagged(&heap[j]) {
                                    break;
                                }
                                i = j
                            }
                            _ => break,
                        }
                    }
                    if i0 == i {
                        continue;
                    }
                    let cell = heap[i];
                    let mut i = i0;
                    while !cell::is_flagged(&heap[i])
                    // loop
                    {
                        let _cell = heap[i];
                        match _cell.tag() {
                            cell::Ref => {
                                let a =
                                    unsafe { addr::from_raw(_cell.value()) };
                                assert_eq!(a.tag(), addr::Heap);
                                let j = a.value() as usize;
                                if i == j {
                                    break;
                                }
                                if heap[i] != cell {
                                    heap[i] = cell;
                                    len += 1;
                                }
                                if cell::is_flagged(&heap[j]) {
                                    break;
                                }
                                i = j;
                            }
                            _ => break,
                        }
                    }
                }
            }
            log::trace!("chain: {}", len);
            trail
                .iter()
                .copied()
                .map(|cell| {
                    debug_assert_eq!(cell.tag(), cell::Ref);
                    unsafe { addr::from_raw(cell.value()) }
                })
                .for_each(|a| {
                    let (addr::Heap, i) = a.into() else { return };
                    cell::unflag(&mut heap[i])
                });
        }
        let now = Instant::now();
        chain(&mut self.heap, &self.trail);
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(chain) {}", dt);
        // Likely wrong (what about the trail?)
        // if marked == 0 {
        //     self.heap.clear();
        //     self.h = self.heap.len();
        //     self.heap.shrink_to(2 * self.regs.len());
        //     return;
        // }
        log::trace!("marked: {}", marked);
        log::trace!("deleted: {}", deleted);
        if marked == self.h {
            self.heap.iter_mut().for_each(cell::unmark);
            return;
        }
        debug_assert_eq!(
            self.heap.iter().copied().filter(cell::is_marked).count(),
            marked
        );
        // Shift all the heap indices.
        // let clone = self.heap.clone();
        // Shift the stack.
        fn sshifter(marked: usize, heap: &mut Vec<Cell>, stck: &mut [Cell]) {
            // for curr in 0..stck.len() {
            //     let Some(next) = cell::hget(&mut stck[curr]) else {
            //         continue;
            //     };
            //     cell::hput(
            //         &mut stck[curr],
            //         heap[..next].iter().copied().filter(cell::is_marked).count(),
            //     );
            // }
            heap.push(cell::from_ref(addr::reg(addr::MAX)));
            let mut count = 0;
            for curr in 0..stck.len() {
                let Some(next) = cell::hput(&mut stck[curr], curr) else {
                    continue;
                };
                cell::flag(&mut stck[curr]);
                if cell::is_marked(&heap[next]) {
                    cell::mark(&mut stck[curr]);
                }
                mem::swap(&mut stck[curr], &mut heap[next]);
                count += 1;
            }
            // Upward phase.
            let mut dest = marked;
            'out: for curr in (0..heap.len()).rev() {
                if cell::is_marked(&heap[curr]) {
                    dest -= 1;
                }
                while cell::is_flagged(&heap[curr]) {
                    let next = cell::hput(&mut heap[curr], dest).unwrap();
                    cell::unflag(&mut heap[curr]);
                    cell::unmark(&mut heap[curr]);
                    mem::swap(&mut heap[curr], &mut stck[next]);
                    count -= 1;
                }
                if count == 0 {
                    break 'out;
                }
            }
            debug_assert!(count == 0);
            heap.pop();
        }
        let now = Instant::now();
        sshifter(marked, &mut self.heap, &mut self.stack);
        let dt = now.elapsed().as_secs_f64();
        // assert_eq!(clone, self.heap);
        log::trace!("gc(shift stack) {}", dt);
        // Shift the registers.
        fn rshifter(marked: usize, heap: &mut [Cell], regs: &mut [Cell]) {
            // for curr in 0..regs.len() {
            //     let Some(next) = cell::hget(&mut regs[curr]) else {
            //         continue;
            //     };
            //     cell::hput(
            //         &mut regs[curr],
            //         heap[..next].iter().copied().filter(cell::is_marked).count(),
            //     );
            // }
            let mut count = 0;
            for curr in (0..regs.len()).rev() {
                let Some(next) = cell::hput(&mut regs[curr], curr) else {
                    continue;
                };
                cell::flag(&mut regs[curr]);
                cell::mark(&mut regs[curr]);
                mem::swap(&mut regs[curr], &mut heap[next]);
                count += 1;
            }
            // Upward phase.
            let mut dest = marked;
            'out: for curr in (0..heap.len()).rev() {
                if cell::is_marked(&heap[curr]) {
                    dest -= 1;
                    while cell::is_flagged(&heap[curr]) {
                        let next = cell::hput(&mut heap[curr], dest).unwrap();
                        cell::unflag(&mut heap[curr]);
                        cell::unmark(&mut heap[curr]);
                        mem::swap(&mut heap[curr], &mut regs[next]);
                        count -= 1;
                    }
                    if count == 0 {
                        break 'out;
                    }
                }
            }
            debug_assert!(count == 0);
        }
        let now = Instant::now();
        rshifter(marked, &mut self.heap, &mut self.regs[..self.noa as usize]);
        let dt = now.elapsed().as_secs_f64();
        // assert_eq!(clone, self.heap);
        log::trace!("gc(shift regs) {}", dt);
        // Update heap pointers.
        self.hb = self.heap[..self.hb]
            .iter()
            .copied()
            .filter(cell::is_marked)
            .count();
        // Update choice point.
        fn update_chps(
            mut deleted: usize,
            trail: &[Cell],
            mut tr: usize,
            stack: &mut [Cell],
            mut b: usize,
        ) {
            let con = |i: usize| {
                let int = cell::con::Int::try_from(i as isize).unwrap();
                cell::con::from_int(int)
            };
            while b != 0 {
                let noa = unsafe {
                    let cell = stack[b];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                let tr0 = unsafe {
                    let cell = stack[b + 1 + noa + 4];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                deleted -= trail[tr0..tr]
                    .iter()
                    .copied()
                    .filter(cell::is_flagged)
                    .count();
                stack[b + 1 + noa + 4] =
                    cell::from_con(con((tr0 - deleted) as usize));
                tr = tr0;
                b = unsafe {
                    let cell = stack[b + 1 + noa + 2];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                }
            }
        }
        let now = Instant::now();
        update_chps(deleted, &self.trail, self.tr, &mut self.stack, self.b);
        self.tr -= deleted;
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(chps-tr) {}", dt);
        // Compact the trail.
        let now = Instant::now();
        self.trail.retain(|cell| !cell::is_flagged(cell));
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(compact trail) {}", dt);
        // Shift the trail.
        fn tshifter(marked: usize, heap: &mut [Cell], trail: &mut [Cell]) {
            // for curr in 0..trail.len() {
            //     let Some(next) = cell::hget(&mut trail[curr]) else {
            //         continue;
            //     };
            //     if cell::is_marked(&heap[next]) {
            //         cell::hput(
            //             &mut trail[curr],
            //             heap[..next].iter().copied().filter(cell::is_marked).count(),
            //         );
            //     }
            // }
            let mut count = 0;
            for curr in 0..trail.len() {
                let cell = trail[curr];
                debug_assert_eq!(cell.tag(), cell::Ref);
                let a = unsafe { addr::from_raw(cell.value()) };
                let addr::Heap = a.tag() else { continue };
                let next = a.value() as usize;
                if cell::is_marked(&heap[next]) {
                    trail[curr] = heap[next];
                    let mut cell = cell::from_ref(addr::reg(curr));
                    cell::flag(&mut cell);
                    cell::mark(&mut cell);
                    heap[next] = cell;
                    count += 1;
                }
            }
            // Upward phase.
            let mut dest = marked;
            for curr in (0..heap.len()).rev() {
                if cell::is_marked(&heap[curr]) {
                    dest -= 1;
                    if cell::is_flagged(&heap[curr]) {
                        let cell = heap[curr];
                        assert_eq!(cell.tag(), cell::Ref);
                        let a = unsafe { addr::from_raw(cell.value()) };
                        let addr::Reg = a.tag() else { unreachable!() };
                        let next = a.value() as usize;
                        heap[curr] = trail[next];
                        trail[next] = cell::from_ref(addr::heap(dest));
                        count -= 1;
                    }
                    if count == 0 {
                        break;
                    }
                }
            }
            debug_assert!(count == 0);
        }
        let now = Instant::now();
        tshifter(marked, &mut self.heap, &mut self.trail);
        let dt = now.elapsed().as_secs_f64();
        // assert_eq!(clone, self.heap);
        log::trace!("gc(shift trail) {}", dt);
        // Shift the heap.
        fn hshifter(marked: usize, heap: &mut [Cell]) {
            // Upward phase.
            let mut dest = marked;
            for curr in (0..heap.len()).rev() {
                if cell::is_marked(&heap[curr]) {
                    dest -= 1;
                    while cell::is_flagged(&heap[curr]) {
                        let next = cell::hput(&mut heap[curr], dest).unwrap();
                        cell::unflag(&mut heap[curr]);
                        heap.swap(curr, next);
                    }
                    if !cell::is_flagged(&heap[curr]) {
                        match cell::hget(&heap[curr]) {
                            Some(next) => {
                                if curr > next {
                                    debug_assert!(cell::is_marked(&heap[next]));
                                    cell::flag(&mut heap[curr]);
                                    cell::hput(&mut heap[curr], curr);
                                    heap.swap(curr, next);
                                } else if curr == next {
                                    cell::hput(&mut heap[curr], dest);
                                }
                            }
                            _ => (),
                        }
                    }
                }
            }
            // Downward phase.
            let mut dest = 0;
            for curr in 0..heap.len() {
                if cell::is_marked(&heap[curr]) {
                    while cell::is_flagged(&heap[curr]) {
                        let next = cell::hput(&mut heap[curr], dest).unwrap();
                        cell::unflag(&mut heap[curr]);
                        heap.swap(curr, next);
                    }
                    if !cell::is_flagged(&heap[curr]) {
                        match cell::hget(&heap[curr]) {
                            Some(next) => {
                                if curr < next {
                                    debug_assert!(cell::is_marked(&heap[next]));
                                    cell::flag(&mut heap[curr]);
                                    cell::hput(&mut heap[curr], curr);
                                    heap.swap(curr, next);
                                } else if curr == next {
                                    cell::hput(&mut heap[curr], dest);
                                }
                            }
                            _ => (),
                        }
                    }
                    dest += 1;
                }
            }
        }
        let now = Instant::now();
        hshifter(marked, &mut self.heap);
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(shift heap) {}", dt);
        // Compact the heap.
        let now = Instant::now();
        self.heap.retain(cell::is_marked);
        self.heap.iter_mut().for_each(cell::unmark);
        self.h = self.heap.len();
        let dt = now.elapsed().as_secs_f64();
        log::trace!("gc(compact heap) {}", dt);
    }

    fn gc_con<T>(
        &mut self,
        strg: &mut Storage<T>,
        cput: fn(&mut Storage<T>, con::Con) -> Option<con::Con>,
        cget: fn(con::Con) -> Option<usize>,
    ) {
        // Gathering.
        let len = strg.len();
        strg.values.iter_mut().for_each(|value| value.0 = len);
        // Instructions.
        self.code.iter().for_each(|insn| {
            #[cfg(any(feature = "linear", feature = "native"))]
            {
                match insn.tag0() {
                    insn::Halt => return,
                    _ => (),
                }
            }
            match insn.tag() {
                insn::Put => {
                    let insn = unsafe { put::from_raw(insn.value()) };
                    let value = insn.value() >> arity::BITS;
                    match insn.tag() {
                        put::Structure => {
                            debug_assert_eq!(value >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(value as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        put::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Get => {
                    let insn = unsafe { get::from_raw(insn.value()) };
                    let value = insn.value() >> arity::BITS;
                    match insn.tag() {
                        get::Structure => {
                            debug_assert_eq!(value >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(value as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        get::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Set => {
                    let insn = unsafe { set::from_raw(insn.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        set::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Uni => {
                    let insn = unsafe { uni::from_raw(insn.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        uni::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Ctl => {
                    let insn = unsafe { ctl::from_raw(insn.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        ctl::Call | ctl::Execute => {
                            let pa = unsafe {
                                let value = value & ((1 << pa::BITS) - 1);
                                pa::from_raw(value)
                            };
                            let pa::Runtime = pa.tag() else { return };
                            debug_assert_eq!(pa.value() >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(pa.value() as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                _ => (),
            }
        });
        self.strgs.cons.values.iter_mut().for_each(|(idx0, cons)| {
            cons.keys().copied().for_each(|c| {
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx;
                    *idx0 = 1;
                }
            });
        });
        self.strgs.strs.values.iter_mut().for_each(|(idx0, strs)| {
            strs.keys().copied().for_each(|pi| {
                let c = con::from_atom(pi.name());
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx;
                    *idx0 = 1;
                }
            });
        });
        let mut pi_pa = false;
        self.pi_pa.keys().copied().for_each(|pi| {
            let c = con::from_atom(pi.name());
            if let Some(idx) = cget(c) {
                strg.values[idx].0 = idx;
                pi_pa = true;
            }
        });
        // Cells.
        for cells in
            [&self.regs[..self.noa as _], &self.heap, &self.stack, &self.ball]
        {
            for cell in cells.iter() {
                let cell::Con = cell.tag() else { continue };
                let c = unsafe { con::from_raw(cell.value()) };
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx
                }
            }
        }
        self.istorage.values().for_each(|storage| {
            storage.iter().for_each(|&(cell, ref cells)| {
                cells.iter().copied().for_each(|cell| {
                    let cell::Con = cell.tag() else { return };
                    let c = unsafe { con::from_raw(cell.value()) };
                    if let Some(idx) = cget(c) {
                        strg.values[idx].0 = idx
                    }
                });
                let cell::Con = cell.tag() else { return };
                let c = unsafe { con::from_raw(cell.value()) };
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx
                }
            });
        });
        // Shift.
        {
            let mut size = 0;
            strg.values.iter_mut().for_each(|(idx, _)| {
                if *idx >= len {
                    return;
                }
                *idx = size;
                size += 1;
            });
        }
        // Instructions.
        self.code.iter_mut().for_each(|insn0| {
            #[cfg(any(feature = "linear", feature = "native"))]
            {
                match insn0.tag0() {
                    insn::Halt => return,
                    _ => (),
                }
            }
            match insn0.tag() {
                insn::Put => {
                    let insn = unsafe { put::from_raw(insn0.value()) };
                    let mut value = insn.value();
                    let i = (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                    let i = unsafe { arity::from_raw(i) };
                    value >>= arity::BITS;
                    match insn.tag() {
                        put::Structure => {
                            debug_assert_eq!(value >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(value as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(c) = cput(strg, c) {
                                let name =
                                    unsafe { con::atom::from_raw(c.value()) };
                                let pi = Pi::from((name, pi.arity()));
                                *insn0 = Insn::from(put::structure(pi, i))
                            }
                        }
                        put::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(put::constant(c, i))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Get => {
                    let insn = unsafe { get::from_raw(insn0.value()) };
                    let mut value = insn.value();
                    let i = (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                    let i = unsafe { arity::from_raw(i) };
                    value >>= arity::BITS;
                    match insn.tag() {
                        get::Structure => {
                            debug_assert_eq!(value >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(value as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(c) = cput(strg, c) {
                                let name =
                                    unsafe { con::atom::from_raw(c.value()) };
                                let pi = Pi::from((name, pi.arity()));
                                *insn0 = Insn::from(get::structure(pi, i))
                            }
                        }
                        get::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(get::constant(c, i))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Set => {
                    let insn = unsafe { set::from_raw(insn0.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        set::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(set::constant(c))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Uni => {
                    let insn = unsafe { uni::from_raw(insn0.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        uni::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(uni::constant(c))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Ctl => {
                    let insn = unsafe { ctl::from_raw(insn0.value()) };
                    let mut value = insn.value();
                    match insn.tag() {
                        ctl::Call => {
                            let pa = unsafe {
                                let value = value & ((1 << pa::BITS) - 1);
                                pa::from_raw(value)
                            };
                            value >>= pa::BITS;
                            debug_assert_eq!(value >> rg::BITS, 0);
                            let nop = value as rg::Raw;
                            let pa::Runtime = pa.tag() else { return };
                            debug_assert_eq!(pa.value() >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(pa.value() as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(c) = cput(strg, c) {
                                let name =
                                    unsafe { con::atom::from_raw(c.value()) };
                                let pi = Pi::from((name, pi.arity()));
                                let pa = pa::runtime(pi);
                                *insn0 = Insn::from(ctl::call(pa, nop))
                            }
                        }
                        ctl::Execute => {
                            debug_assert_eq!(value >> pa::BITS, 0);
                            let pa = unsafe {
                                // let value = value & ((1 << pa::BITS) - 1);
                                pa::from_raw(value)
                            };
                            let pa::Runtime = pa.tag() else { return };
                            debug_assert_eq!(pa.value() >> con::pi::BITS, 0);
                            let pi = unsafe {
                                con::pi::from_raw(pa.value() as cell::Raw)
                            };
                            let c = con::from_atom(pi.name());
                            if let Some(c) = cput(strg, c) {
                                let name =
                                    unsafe { con::atom::from_raw(c.value()) };
                                let pi = Pi::from((name, pi.arity()));
                                let pa = pa::runtime(pi);
                                *insn0 = Insn::from(ctl::execute(pa))
                            }
                        }
                        _ => (),
                    }
                }
                _ => (),
            }
        });
        self.strgs.cons.values.iter_mut().for_each(|(idx, cons0)| {
            if *idx == 0 {
                return;
            }
            *idx = 0;
            let mut cons = Table::new();
            cons0.iter().for_each(|(&c, &l)| {
                cons.insert(cput(strg, c).unwrap_or(c), l);
            });
            *cons0 = cons
        });
        self.strgs.strs.values.iter_mut().for_each(|(idx, strs0)| {
            if *idx == 0 {
                return;
            }
            *idx = 0;
            let mut strs = Table::new();
            strs0.iter().for_each(|(&pi, &l)| {
                let c = con::from_atom(pi.name());
                let pi = if let Some(c) = cput(strg, c) {
                    let name = unsafe { con::atom::from_raw(c.value()) };
                    Pi::from((name, pi.arity()))
                } else {
                    pi
                };
                strs.insert(pi, l);
            });
            *strs0 = strs
        });
        if pi_pa {
            use hashbrown::HashMap;

            let pi_pa = mem::replace(&mut self.pi_pa, HashMap::new());
            self.pi_pa = pi_pa
                .into_iter()
                .map(|(pi, pa)| {
                    let c = con::from_atom(pi.name());
                    if let Some(c) = cput(strg, c) {
                        let name = unsafe { con::atom::from_raw(c.value()) };
                        let pi = Pi::from((name, pi.arity()));
                        (pi, pa)
                    } else {
                        (pi, pa)
                    }
                })
                .collect();
        }
        // Cells.
        for cells in [
            &mut self.regs[..self.noa as _],
            &mut self.heap,
            &mut self.stack,
            &mut self.ball,
        ] {
            for cell in cells.iter_mut() {
                let cell::Con = cell.tag() else { continue };
                let c0 = unsafe { con::from_raw(cell.value()) };
                if let Some(c) = cput(strg, c0) {
                    if c0.tag() == con::Atom {
                        let pi0 = unsafe { con::pi::from_raw(c0.value()) };
                        let name = unsafe { con::atom::from_raw(c.value()) };
                        let pi = Pi::from((name, pi0.arity()));
                        *cell = cell::from_pi(pi)
                    } else {
                        *cell = cell::from_con(c)
                    }
                }
            }
        }
        self.istorage.values_mut().for_each(|storage| {
            storage.iter_mut().for_each(|(cell, cells)| {
                cells.iter_mut().for_each(|cell| {
                    let cell::Con = cell.tag() else { return };
                    let c0 = unsafe { con::from_raw(cell.value()) };
                    if let Some(c) = cput(strg, c0) {
                        if c0.tag() == con::Atom {
                            let pi0 = unsafe { con::pi::from_raw(c0.value()) };
                            let name =
                                unsafe { con::atom::from_raw(c.value()) };
                            let pi = Pi::from((name, pi0.arity()));
                            *cell = cell::from_pi(pi)
                        } else {
                            *cell = cell::from_con(c)
                        }
                    }
                });
                let cell::Con = cell.tag() else { return };
                let c0 = unsafe { con::from_raw(cell.value()) };
                if let Some(c) = cput(strg, c0) {
                    if c0.tag() == con::Atom {
                        let pi0 = unsafe { con::pi::from_raw(c0.value()) };
                        let name = unsafe { con::atom::from_raw(c.value()) };
                        let pi = Pi::from((name, pi0.arity()));
                        *cell = cell::from_pi(pi)
                    } else {
                        *cell = cell::from_con(c)
                    }
                }
            });
        });
        // Compact.
        strg.indices.retain_mut(|i| {
            if strg.values[*i].0 >= len {
                return false;
            }
            *i = strg.values[*i].0;
            true
        });
        strg.values.retain_mut(|(i, _)| {
            if *i >= len {
                return false;
            }
            *i = 0;
            true
        });
    }

    fn gc_num<T>(
        &mut self,
        strg: &mut Storage<T>,
        cput: fn(&mut Storage<T>, con::Con) -> Option<con::Con>,
        cget: fn(con::Con) -> Option<usize>,
    ) {
        // Gathering.
        let len = strg.len();
        strg.values.iter_mut().for_each(|value| value.0 = len);
        // Instructions.
        self.code.iter().for_each(|insn| {
            #[cfg(any(feature = "linear", feature = "native"))]
            {
                match insn.tag0() {
                    insn::Halt => return,
                    _ => (),
                }
            }
            match insn.tag() {
                insn::Put => {
                    let insn = unsafe { put::from_raw(insn.value()) };
                    let value = insn.value() >> arity::BITS;
                    match insn.tag() {
                        put::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Get => {
                    let insn = unsafe { get::from_raw(insn.value()) };
                    let value = insn.value() >> arity::BITS;
                    match insn.tag() {
                        get::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Set => {
                    let insn = unsafe { set::from_raw(insn.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        set::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                insn::Uni => {
                    let insn = unsafe { uni::from_raw(insn.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        uni::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(idx) = cget(c) {
                                strg.values[idx].0 = idx
                            }
                        }
                        _ => (),
                    }
                }
                _ => (),
            }
        });
        self.strgs.cons.values.iter_mut().for_each(|(idx0, cons)| {
            cons.keys().copied().for_each(|c| {
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx;
                    *idx0 = 1;
                }
            });
        });
        // Cells.
        for cells in
            [&self.regs[..self.noa as _], &self.heap, &self.stack, &self.ball]
        {
            for cell in cells.iter() {
                let cell::Con = cell.tag() else { continue };
                let c = unsafe { con::from_raw(cell.value()) };
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx
                }
            }
        }
        self.istorage.values().for_each(|storage| {
            storage.iter().for_each(|&(cell, ref cells)| {
                cells.iter().copied().for_each(|cell| {
                    let cell::Con = cell.tag() else { return };
                    let c = unsafe { con::from_raw(cell.value()) };
                    if let Some(idx) = cget(c) {
                        strg.values[idx].0 = idx
                    }
                });
                let cell::Con = cell.tag() else { return };
                let c = unsafe { con::from_raw(cell.value()) };
                if let Some(idx) = cget(c) {
                    strg.values[idx].0 = idx
                }
            });
        });
        // Shift.
        {
            let mut size = 0;
            strg.values.iter_mut().for_each(|(idx, _)| {
                if *idx >= len {
                    return;
                }
                *idx = size;
                size += 1;
            });
        }
        // Instructions.
        self.code.iter_mut().for_each(|insn0| {
            #[cfg(any(feature = "linear", feature = "native"))]
            {
                match insn0.tag0() {
                    insn::Halt => return,
                    _ => (),
                }
            }
            match insn0.tag() {
                insn::Put => {
                    let insn = unsafe { put::from_raw(insn0.value()) };
                    let mut value = insn.value();
                    let i = (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                    let i = unsafe { arity::from_raw(i) };
                    value >>= arity::BITS;
                    match insn.tag() {
                        put::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(put::constant(c, i))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Get => {
                    let insn = unsafe { get::from_raw(insn0.value()) };
                    let mut value = insn.value();
                    let i = (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                    let i = unsafe { arity::from_raw(i) };
                    value >>= arity::BITS;
                    match insn.tag() {
                        get::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(get::constant(c, i))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Set => {
                    let insn = unsafe { set::from_raw(insn0.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        set::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(set::constant(c))
                            }
                        }
                        _ => (),
                    }
                }
                insn::Uni => {
                    let insn = unsafe { uni::from_raw(insn0.value()) };
                    let value = insn.value();
                    match insn.tag() {
                        uni::Constant => {
                            debug_assert_eq!(value >> con::BITS, 0);
                            let c =
                                unsafe { con::from_raw(value as cell::Raw) };
                            if let Some(c) = cput(strg, c) {
                                *insn0 = Insn::from(uni::constant(c))
                            }
                        }
                        _ => (),
                    }
                }
                _ => (),
            }
        });
        self.strgs.cons.values.iter_mut().for_each(|(idx, cons0)| {
            if *idx == 0 {
                return;
            }
            *idx = 0;
            let mut cons = Table::new();
            cons0.iter().for_each(|(&c, &l)| {
                cons.insert(cput(strg, c).unwrap_or(c), l);
            });
            *cons0 = cons
        });
        // Cells.
        for cells in [
            &mut self.regs[..self.noa as _],
            &mut self.heap,
            &mut self.stack,
            &mut self.ball,
        ] {
            for cell in cells.iter_mut() {
                let cell::Con = cell.tag() else { continue };
                let c0 = unsafe { con::from_raw(cell.value()) };
                if let Some(c) = cput(strg, c0) {
                    *cell = cell::from_con(c)
                }
            }
        }
        self.istorage.values_mut().for_each(|storage| {
            storage.iter_mut().for_each(|(cell, cells)| {
                cells.iter_mut().for_each(|cell| {
                    let cell::Con = cell.tag() else { return };
                    let c0 = unsafe { con::from_raw(cell.value()) };
                    if let Some(c) = cput(strg, c0) {
                        *cell = cell::from_con(c)
                    }
                });
                let cell::Con = cell.tag() else { return };
                let c0 = unsafe { con::from_raw(cell.value()) };
                if let Some(c) = cput(strg, c0) {
                    *cell = cell::from_con(c)
                }
            });
        });
        // Compact.
        strg.indices.retain_mut(|i| {
            if strg.values[*i].0 >= len {
                return false;
            }
            *i = strg.values[*i].0;
            true
        });
        strg.values.retain_mut(|(i, _)| {
            if *i >= len {
                return false;
            }
            *i = 0;
            true
        });
    }

    fn gc_flts(&mut self) {
        let cput = |strg: &mut Storage<_>, c: con::Con| -> Option<con::Con> {
            let con::Flt = c.tag() else { return None };
            let flt = unsafe { con::flt::from_raw(c.value()) };
            let idx = flt.value() as usize;
            //
            let idx = strg.values[idx].0 as cell::Raw;
            //
            let flt = unsafe { con::flt::from_raw(idx) };
            Some(con::from_flt(flt))
        };
        let cget = |c: con::Con| -> Option<usize> {
            let con::Flt = c.tag() else { return None };
            let flt = unsafe { con::flt::from_raw(c.value()) };
            let idx = flt.value() as usize;
            Some(idx)
        };
        let mut strg = mem::replace(&mut self.strgs.flts, Storage::new());
        self.gc_num(&mut strg, cput, cget);
        self.strgs.flts = strg
    }

    fn gc_ints(&mut self) {
        let cput = |strg: &mut Storage<_>, c: con::Con| -> Option<con::Con> {
            let con::Int = c.tag() else { return None };
            let int = unsafe { con::int::from_raw(c.value()) };
            let con::int::Huge = int.tag() else {
                return None;
            };
            let idx = int.value() as usize;
            //
            let idx = strg.values[idx].0 as cell::Raw;
            //
            let int = unsafe {
                let value =
                    con::int::Huge as cell::Raw | idx << con::int::tag::BITS;
                con::int::from_raw(value)
            };
            Some(con::from_int(int))
        };
        let cget = |c: con::Con| -> Option<usize> {
            let con::Int = c.tag() else { return None };
            let int = unsafe { con::int::from_raw(c.value()) };
            let con::int::Huge = int.tag() else {
                return None;
            };
            let idx = int.value() as usize;
            Some(idx)
        };
        let mut strg = mem::replace(&mut self.strgs.ints, Storage::new());
        self.gc_num(&mut strg, cput, cget);
        self.strgs.ints = strg
    }

    fn gc_atoms(&mut self) {
        let cput = |strg: &mut Storage<_>, c: con::Con| -> Option<con::Con> {
            let con::Atom = c.tag() else { return None };
            let atom = unsafe { con::pi::from_raw(c.value()).name() };
            let con::atom::Huge = atom.tag() else {
                return None;
            };
            let idx = atom.value() as usize;
            //
            let idx = strg.values[idx].0 as cell::Raw;
            //
            let atom = unsafe {
                let value = (idx as con::atom::Raw)
                    | (con::atom::Huge as con::atom::Raw)
                        << con::atom::len::BITS;
                let value = value as cell::Raw;
                con::atom::from_raw(value << arity::BITS)
            };
            Some(con::from_atom(atom))
        };
        let cget = |c: con::Con| -> Option<usize> {
            let con::Atom = c.tag() else { return None };
            let atom = unsafe { con::pi::from_raw(c.value()).name() };
            let con::atom::Huge = atom.tag() else {
                return None;
            };
            let idx = atom.value() as usize;
            Some(idx)
        };
        let mut strg = mem::replace(&mut self.strgs.atoms, Storage::new());
        self.gc_con(&mut strg, cput, cget);
        self.strgs.atoms = strg
    }

    pub(crate) fn gc_code(&mut self) {
        /*
        // Marking phase.
        fn marker(marked: &mut usize, code: &mut [Insn], p: usize) {
            if code.get(p).is_none() || insn::is_marked(&code[p]) {
                return;
            }
            // 'cut_block: {
            //     if p == 0 {
            //         break 'cut_block;
            //     }
            //     let insn = code[p - 1];
            //     let insn::Cut = insn.tag() else {
            //         break 'cut_block;
            //     };
            //     let insn = unsafe { cut::from_raw(insn.value()) };
            //     let cut::Block = insn.tag() else {
            //         break 'cut_block;
            //     };
            //     *marked += 1;
            //     insn::mark(&mut code[p]);
            // }
            let mut exit = 0;
            for p in p.. {
                if !insn::is_marked(&code[p]) {
                    *marked += 1;
                }
                insn::mark(&mut code[p]);
                let insn = code[p];
                match (insn.tag(), insn.value()) {
                    (insn::Ctl, insn) if exit == 0 => {
                        let insn = unsafe { ctl::from_raw(insn) };
                        {
                            let value = insn.value();
                            match insn.tag() {
                                ctl::Call | ctl::Execute => {
                                    let pa = unsafe {
                                        let value =
                                            value & ((1 << pa::BITS) - 1);
                                        pa::from_raw(value)
                                    };
                                    if let pa::Compiled = pa.tag() {
                                        debug_assert_eq!(
                                            pa.value() >> con::pi::BITS,
                                            0
                                        );
                                        let p =
                                            (pa.value() >> arity::BITS) as _;
                                        marker(marked, code, p)
                                    }
                                }
                                _ => (),
                            }
                        }
                        match insn.tag() {
                            ctl::Execute | ctl::Return | ctl::Proceed => break,
                            _ => (),
                        }
                    }
                    (insn::Chc, insn) => {
                        let insn = unsafe { chc::from_raw(insn) };
                        match insn.tag() {
                            chc::TryMeElse => exit += 1,
                            chc::TrustMe => exit -= 1,
                            _ => (),
                        }
                    }
                    _ => (),
                }
            }
        }
        let mut marked = 0;
        self.pi_pa.values().for_each(|pa| {
            let pa::Compiled = pa.tag() else { return };
            let p = (pa.value() >> arity::BITS) as _;
            marker(&mut marked, &mut self.code[..], p)
        });
        marker(&mut marked, &mut self.code[..], self.p);
        marker(&mut marked, &mut self.code[..], self.cp);
        fn mark_envs(
            marked: &mut usize,
            code: &mut [Insn],
            stack: &[Cell],
            mut e: usize,
        ) {
            while e != 0 {
                let cp = unsafe {
                    let cell = stack[e + 1];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                marker(marked, code, cp);
                e = unsafe {
                    let cell = stack[e];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                }
            }
        }
        mark_envs(&mut marked, &mut self.code[..], &self.stack, self.e);
        fn mark_chps(
            marked: &mut usize,
            code: &mut [Insn],
            stack: &[Cell],
            mut b: usize,
        ) {
            while b != 0 {
                let noa = unsafe {
                    let cell = stack[b];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                let ce = unsafe {
                    let cell = stack[b + 1 + noa];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                mark_envs(marked, code, stack, ce);
                let cp = unsafe {
                    let cell = stack[b + 1 + noa + 1];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                marker(marked, code, cp);
                let bp = unsafe {
                    let cell = stack[b + 1 + noa + 3];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                marker(marked, code, bp);
                b = unsafe {
                    let cell = stack[b + 1 + noa + 2];
                    let c = cell::con::from_raw(cell.value());
                    let int = cell::con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                }
            }
        }
        mark_chps(&mut marked, &mut self.code[..], &self.stack, self.b);
        log::debug!("gc(code): marked {} len {}", marked, self.code.len());
        if marked == 0 {
            self.code.clear();
        }
        // How to shift and update all the addresses? How to handle `bp`?
        self.code.iter_mut().for_each(insn::unmark);
        // */
        /*
        fn marker(marked: &mut usize, code: &mut [Insn], p: usize) {
            // if insn::is_marked(&code[p]) {
            //     return;
            // }
            let (mut prev, mut curr) = (p, p);
            'outer: loop {
                '_ascent: while !insn::is_flagged(&code[curr]) {
                    insn::flag(&mut code[curr]);
                    insn::mark(&mut code[curr]);
                    *marked += 1;
                    let insn = code[curr];
                    match insn.tag() {}
                }
            }
            let mut exit = 0;
            for insn in code[p..].iter_mut() {
                insn::mark(insn);
                match (insn.tag(), insn.value()) {
                    (insn::Ctl, insn) if exit == 0 => {
                        let insn = unsafe { ctl::from_raw(insn) };
                        match insn.tag() {
                            ctl::Execute | ctl::Return | ctl::Proceed => break,
                            _ => (),
                        }
                    }
                    (insn::Chc, insn) => {
                        let insn = unsafe { chc::from_raw(insn) };
                        match insn.tag() {
                            chc::TryMeElse => exit += 1,
                            chc::TrustMe => exit -= 1,
                            _ => (),
                        }
                    }
                    _ => (),
                }
            }
        }
        // */
        use hashbrown::HashSet;

        let addrs = {
            {
                let len = self.code.len() as insn::Raw;
                debug_assert!(self.pi_pa.values().all(|&pa| match pa.tag() {
                    pa::Compiled => pa.value() >> arity::BITS < len,
                    _ => true,
                }));
            }
            let mut addrs = HashSet::new();
            addrs.insert(self.p);
            addrs.insert(self.cp);
            let mut pdl: Vec<_> = self
                .pi_pa
                .values()
                .filter_map(|&pa| match pa.tag() {
                    pa::Runtime => unreachable!(),
                    pa::Function => None,
                    pa::Compiled => Some((pa.value() >> arity::BITS) as usize),
                })
                .collect();
            // if self.p < insn::addr::MAX as usize {
            //     pdl.push(self.p);
            // }
            // if self.cp < insn::addr::MAX as usize {
            //     pdl.push(self.cp);
            // }
            while let Some(p) = pdl.pop() {
                debug_assert!(
                    self.code.get(p).is_some(),
                    "{} {}",
                    p,
                    self.code.len()
                );
                if !addrs.insert(p) {
                    continue;
                }
                let mut exit = 0;
                for insn in self.code[p..].iter_mut() {
                    // insn::mark(insn);
                    match (insn.tag(), insn.value()) {
                        (insn::Ctl, insn) => {
                            let insn = unsafe { ctl::from_raw(insn) };
                            {
                                let value = insn.value();
                                match insn.tag() {
                                    ctl::Call | ctl::Execute => {
                                        let pa = unsafe {
                                            let value =
                                                value & ((1 << pa::BITS) - 1);
                                            pa::from_raw(value)
                                        };
                                        if let pa::Compiled = pa.tag() {
                                            debug_assert_eq!(
                                                pa.value() >> con::pi::BITS,
                                                0
                                            );
                                            let p = (pa.value() >> arity::BITS)
                                                as _;
                                            pdl.push(p);
                                        }
                                    }
                                    _ => (),
                                }
                            }
                            match insn.tag() {
                                ctl::Execute | ctl::Return | ctl::Proceed
                                    if exit == 0 =>
                                {
                                    break;
                                }
                                _ => (),
                            }
                        }
                        (insn::Chc, insn) => {
                            let insn = unsafe { chc::from_raw(insn) };
                            match insn.tag() {
                                chc::TryMeElse => exit += 1,
                                chc::TrustMe => exit -= 1,
                                _ => (),
                            }
                        }
                        _ => (),
                    }
                }
            }
            fn collect_envs(
                stack: &[Cell],
                mut e: usize,
                addrs: &mut HashSet<usize>,
            ) {
                while e != 0 {
                    let cp = unsafe {
                        let cell = stack[e + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    addrs.insert(cp);
                    e = unsafe {
                        let cell = stack[e];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    }
                }
            }
            collect_envs(&self.stack, self.e, &mut addrs);
            fn collect_chps(
                stack: &[Cell],
                mut b: usize,
                addrs: &mut HashSet<usize>,
            ) {
                while b != 0 {
                    let noa = unsafe {
                        let cell = stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    let ce = unsafe {
                        let cell = stack[b + 1 + noa];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    collect_envs(stack, ce, addrs);
                    let cp = unsafe {
                        let cell = stack[b + 1 + noa + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    addrs.insert(cp);
                    let bp = unsafe {
                        let cell = stack[b + 1 + noa + 3];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    addrs.insert(bp);
                    b = unsafe {
                        let cell = stack[b + 1 + noa + 2];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    }
                }
            }
            collect_chps(&self.stack, self.b, &mut addrs);
            addrs
        };
        // log::debug!("addrs: {:?}", addrs);
        let mut ss = Vec::new();
        let mut p0 = 0;
        let mut exit = 0;
        for p in 0..self.code.len() {
            let insn = self.code[p];
            #[cfg(any(feature = "linear", feature = "native"))]
            {
                match insn.tag0() {
                    insn::Halt => {
                        debug_assert_eq!(p0, p);
                        if addrs.iter().any(|&q| p0 <= q && q <= p) {
                            insn::mark(&mut self.code[p]);
                        } else {
                            ss.push((p + 1, p + 1 - p0));
                        }
                        p0 = p + 1;
                        continue;
                    }
                    _ => (),
                }
            }
            match (insn.tag(), insn.value()) {
                (insn::Ctl, insn) if exit == 0 => {
                    let insn = unsafe { ctl::from_raw(insn) };
                    match insn.tag() {
                        ctl::Execute | ctl::Return | ctl::Proceed => {
                            if addrs.iter().any(|&q| p0 <= q && q <= p) {
                                self.code[p0..p + 1]
                                    .iter_mut()
                                    .for_each(insn::mark);
                            } else {
                                ss.push((p + 1, p + 1 - p0));
                            }
                            p0 = p + 1;
                        }
                        _ => (),
                    }
                }
                (insn::Chc, insn) => {
                    let insn = unsafe { chc::from_raw(insn) };
                    match insn.tag() {
                        chc::TryMeElse => exit += 1,
                        chc::TrustMe => exit -= 1,
                        _ => (),
                    }
                }
                _ => (),
            }
        }
        if ss.is_empty() {
            self.code.iter_mut().for_each(insn::unmark);
            return;
        }
        debug_assert!(
            ss.iter().copied().map(|(_, s)| s).sum::<usize>()
                <= self.code.len()
        );
        // log::debug!("ss: {} {} {:?}", self.p, self.cp, ss);
        {
            let update_addr = |mut q| {
                if q < insn::addr::MAX as usize {
                    // let q0 = q;
                    q -= ss
                        .iter()
                        .copied()
                        .filter(|&(p, _)| p <= q)
                        .map(|(_, s)| s)
                        .sum::<usize>();
                    // if q0 != q {
                    //     log::debug!("q {} -> {}", q0, q);
                    // }
                }
                q
            };
            // Compact.
            self.code.retain(insn::is_marked);
            self.code.iter_mut().for_each(insn::unmark);
            self.p = update_addr(self.p);
            self.cp = update_addr(self.cp);
            let update_pa = |pa: crate::Pa| {
                let (arity, mut q) = match pa.tag() {
                    // pa::Runtime => unreachable!(),
                    pa::Runtime => return None,
                    pa::Function => return None,
                    pa::Compiled => {
                        let value = pa.value() as usize;
                        (value & ((1 << arity::BITS) - 1), value >> arity::BITS)
                    }
                };
                q = update_addr(q);
                let arity = unsafe { arity::from_raw(arity as _) };
                Some(pa::compiled(arity, q as insn::addr::Raw))
            };
            for pa in self.pi_pa.values_mut() {
                let Some(new) = update_pa(*pa) else { continue };
                *pa = new;
            }
            {
                let len = self.code.len() as insn::Raw;
                debug_assert!(self.pi_pa.values().all(|&pa| match pa.tag() {
                    pa::Compiled => pa.value() >> arity::BITS < len,
                    _ => true,
                }));
            }
            for p in 0..self.code.len() {
                let insn = self.code[p];
                #[cfg(any(feature = "linear", feature = "native"))]
                {
                    match insn.tag0() {
                        insn::Halt => continue,
                        _ => (),
                    }
                }
                let insn::Ctl = insn.tag() else { continue };
                let insn = unsafe { ctl::from_raw(insn.value()) };
                let mut value = insn.value();
                match insn.tag() {
                    ctl::Call => {
                        let pa = unsafe {
                            let value = value & ((1 << pa::BITS) - 1);
                            pa::from_raw(value)
                        };
                        let Some(pa) = update_pa(pa) else { continue };
                        value >>= pa::BITS;
                        let nop = // unsafe
                        {
                            let value = value & ((1 << rg::BITS) - 1);
                            // rg::from_raw(value as rg::Raw)
                            value as rg::Raw
                        };
                        self.code[p] = Insn::from(ctl::call(pa, nop));
                    }
                    ctl::Execute => {
                        debug_assert_eq!(value >> pa::BITS, 0);
                        let pa = unsafe {
                            let value = value & ((1 << pa::BITS) - 1);
                            pa::from_raw(value)
                        };
                        let Some(pa) = update_pa(pa) else { continue };
                        self.code[p] = Insn::from(ctl::execute(pa));
                    }
                    _ => (),
                }
            }
            {
                use hashbrown::HashMap;

                use crate::debug::P;

                // log::debug!(
                //     "pi code: {:?} {}",
                //     P(&*self, &self.code[..]),
                //     self.code.len()
                // );
                let p_pi: HashMap<_, _> = self
                    .pi_pa
                    .iter()
                    .filter_map(|(&pi, &pa)| match pa.tag() {
                        pa::Compiled => {
                            Some(((pa.value() >> arity::BITS) as usize, pi))
                        }
                        _ => None,
                    })
                    // .inspect(|&(p, pi)| {
                    //     log::debug!(
                    //         "{:?}: {}",
                    //         P(&*self, pi),
                    //         p
                    //     );
                    // })
                    .collect();
                let mut p = 0;
                while p < self.code.len() {
                    match p_pi.get(&p) {
                        Some(pi) => log::debug!("{:?}", P(&*self, *pi)),
                        None => log::debug!("unknown"),
                    }
                    let mut exit = 0;
                    for (i, &insn) in self.code[p..].iter().enumerate() {
                        log::debug!("{} {:?}", p + i, P(&*self, insn));
                        #[cfg(any(feature = "linear", feature = "native"))]
                        {
                            match insn.tag0() {
                                insn::Halt => {
                                    p += 1;
                                    break;
                                }
                                _ => (),
                            }
                        }
                        match (insn.tag(), insn.value()) {
                            (insn::Ctl, insn) if exit == 0 => {
                                let insn = unsafe { ctl::from_raw(insn) };
                                match insn.tag() {
                                    ctl::Execute
                                    | ctl::Return
                                    | ctl::Proceed => {
                                        p += i + 1;
                                        break;
                                    }
                                    _ => (),
                                }
                            }
                            (insn::Chc, insn) => {
                                let insn = unsafe { chc::from_raw(insn) };
                                match insn.tag() {
                                    chc::TryMeElse => exit += 1,
                                    chc::TrustMe => exit -= 1,
                                    _ => (),
                                }
                            }
                            _ => (),
                        }
                    }
                }
            }
            fn update_envs(
                ss: &[(usize, usize)],
                stack: &mut [Cell],
                mut e: usize,
            ) {
                let con = |i: usize| {
                    let int = cell::con::Int::try_from(i as isize).unwrap();
                    cell::con::from_int(int)
                };
                let update_addr = |mut q| {
                    if q < insn::addr::MAX as usize {
                        q -= ss
                            .iter()
                            .copied()
                            .filter(|&(p, _)| p <= q)
                            .map(|(_, s)| s)
                            .sum::<usize>();
                    }
                    q
                };
                while e != 0 && !cell::is_marked(&stack[e]) {
                    cell::mark(&mut stack[e]);
                    let cp = unsafe {
                        let cell = stack[e + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    stack[e + 1] = cell::from_con(con(update_addr(cp)));
                    e = unsafe {
                        let cell = stack[e];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    }
                }
            }
            update_envs(&ss, &mut self.stack[..], self.e);
            fn update_chps(
                ss: &[(usize, usize)],
                stack: &mut [Cell],
                mut b: usize,
            ) {
                let con = |i: usize| {
                    let int = cell::con::Int::try_from(i as isize).unwrap();
                    cell::con::from_int(int)
                };
                let update_addr = |mut q| {
                    if q < insn::addr::MAX as usize {
                        q -= ss
                            .iter()
                            .copied()
                            .filter(|&(p, _)| p <= q)
                            .map(|(_, s)| s)
                            .sum::<usize>();
                    }
                    q
                };
                while b != 0 && !cell::is_marked(&stack[b]) {
                    cell::mark(&mut stack[b]);
                    let noa = unsafe {
                        let cell = stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    let ce = unsafe {
                        let cell = stack[b + 1 + noa];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    update_envs(ss, stack, ce);
                    let cp = unsafe {
                        let cell = stack[b + 1 + noa + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    stack[b + 1 + noa + 1] =
                        cell::from_con(con(update_addr(cp)));
                    let bp = unsafe {
                        let cell = stack[b + 1 + noa + 3];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    stack[b + 1 + noa + 3] =
                        cell::from_con(con(update_addr(bp)));
                    b = unsafe {
                        let cell = stack[b + 1 + noa + 2];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    }
                }
            }
            update_chps(&ss, &mut self.stack[..], self.b);
            self.stack.iter_mut().for_each(cell::unmark);
        }
        {
            // Reset.
            {
                let strg = &mut self.strgs.cons;
                let len = strg.len();
                strg.values.iter_mut().for_each(|value| value.0 = len);
                let strg = &mut self.strgs.strs;
                let len = strg.len();
                strg.values.iter_mut().for_each(|value| value.0 = len);
            }
            for insn in self.code.iter() {
                #[cfg(any(feature = "linear", feature = "native"))]
                {
                    match insn.tag0() {
                        insn::Halt => continue,
                        _ => (),
                    }
                }
                let insn::SwO = insn.tag() else { continue };
                let insn = unsafe { swo::from_raw(insn.value()) };
                match insn.tag() {
                    swo::Cons => {
                        let idx = (insn.value() >> arity::BITS) as usize;
                        self.strgs.cons.values[idx].0 = idx;
                    }
                    swo::Strs => {
                        let idx = (insn.value() >> arity::BITS) as usize;
                        self.strgs.strs.values[idx].0 = idx;
                    }
                    _ => (),
                }
            }
            // Shift.
            {
                let strg = &mut self.strgs.cons;
                let len = strg.len();
                let mut size = 0;
                strg.values.iter_mut().for_each(|(idx, _)| {
                    if *idx >= len {
                        return;
                    }
                    *idx = size;
                    size += 1;
                });
                let strg = &mut self.strgs.strs;
                let len = strg.len();
                let mut size = 0;
                strg.values.iter_mut().for_each(|(idx, _)| {
                    if *idx >= len {
                        return;
                    }
                    *idx = size;
                    size += 1;
                });
            }
            // Update.
            for p in 0..self.code.len() {
                let insn = self.code[p];
                #[cfg(any(feature = "linear", feature = "native"))]
                {
                    match insn.tag0() {
                        insn::Halt => continue,
                        _ => (),
                    }
                }
                let insn::SwO = insn.tag() else { continue };
                let insn = unsafe { swo::from_raw(insn.value()) };
                match insn.tag() {
                    swo::Cons => {
                        let value = insn.value();
                        let arity =
                            (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                        let arity = unsafe { arity::from_raw(arity as _) };
                        let idx = (value >> arity::BITS) as usize;
                        let idx = self.strgs.cons.values[idx].0 as insn::Raw;
                        self.code[p] = Insn::from(swo::cons(arity, idx));
                    }
                    swo::Strs => {
                        let value = insn.value();
                        let arity =
                            (value & ((1 << arity::BITS) - 1)) as arity::Raw;
                        let arity = unsafe { arity::from_raw(arity as _) };
                        let idx = (value >> arity::BITS) as usize;
                        let idx = self.strgs.strs.values[idx].0 as insn::Raw;
                        self.code[p] = Insn::from(swo::strs(arity, idx));
                    }
                    _ => (),
                }
            }
            // Compact.
            {
                let strg = &mut self.strgs.cons;
                let len = strg.len();
                strg.indices.retain_mut(|i| {
                    if strg.values[*i].0 >= len {
                        return false;
                    }
                    *i = strg.values[*i].0;
                    true
                });
                strg.values.retain_mut(|(i, _)| {
                    if *i >= len {
                        return false;
                    }
                    *i = 0;
                    true
                });
                let strg = &mut self.strgs.strs;
                let len = strg.len();
                strg.indices.retain_mut(|i| {
                    if strg.values[*i].0 >= len {
                        return false;
                    }
                    *i = strg.values[*i].0;
                    true
                });
                strg.values.retain_mut(|(i, _)| {
                    if *i >= len {
                        return false;
                    }
                    *i = 0;
                    true
                });
            }
        }
    }

    /*
    fn walk_instructions<F>(&self, mut f: F)
    where
        F: FnMut(Insn),
    {
        self.code.iter().copied().for_each(&mut f);
    }

    fn walk_storages<F>(&self, mut f: F)
    where
        F: FnMut(Cell),
    {
        self.regs[..self.noa as _].iter().copied().for_each(&mut f);
        self.heap.iter().copied().for_each(&mut f);
        self.stack.iter().copied().for_each(&mut f);
        self.ball.iter().copied().for_each(&mut f);
        self.istorage.values().for_each(|storage| {
            storage.iter().for_each(|&(cell, ref cells)| {
                f(cell);
                cells.iter().copied().for_each(&mut f);
            });
        });
    }
    // */
}
