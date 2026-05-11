use core::cmp::Ordering;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use core::sync::atomic::Ordering as AtomicOrdering;

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity, Cell, Machine, Pa, Pi};
use crate::{addr, cell};

impl Machine {
    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    #[inline(never)]
    pub(crate) fn interrupt_handler(&mut self) -> Option<Pa> {
        if self.ball.is_empty() && self.interrupt.load(AtomicOrdering::SeqCst) {
            // let pi = match self.address_predicate(&pa) {
            //     Some(pi) => pi,
            //     None => {
            //         let call = self.mk_atom("call").unwrap();
            //         let arity = Arity::try_from(1).unwrap();
            //         Pi::from((call, arity))
            //     }
            // };
            let pi = match self.code_pi(self.p) {
                Some(pi) => pi,
                None => {
                    let call = self.mk_atom("call").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((call, arity))
                }
            };
            let cell = self.interruption_error(pi);
            Some(self.throw(cell))
        } else {
            None
        }
    }

    #[inline(never)]
    pub fn memory_handler(&mut self) -> Option<Pa> {
        use core::cmp;

        if !self.ball.is_empty() {
            return None;
        }
        let resource_err = |mchn: &mut Machine, resource: &str| -> Pa {
            // let pi = match mchn.address_predicate(&pa) {
            //     Some(pi) => pi,
            //     None => {
            //         let call = mchn.mk_atom("call").unwrap();
            //         let arity = Arity::try_from(1).unwrap();
            //         Pi::from((call, arity))
            //     }
            // };
            let resource = mchn.mk_atom(resource).unwrap();
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let call = mchn.mk_atom("call").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((call, arity))
                }
            };
            let cell = mchn.resource_error(resource, pi);
            mchn.throw(cell)
        };
        let reserve = 2 * self.regs.len();
        let mut forced = false;
        loop {
            // Shrink.
            let len = self.strgs.cons.len();
            self.strgs.cons.shrink_to(4 * len + 2 * reserve);
            let len = self.strgs.strs.len();
            self.strgs.strs.shrink_to(4 * len + 2 * reserve);
            let len = self.strgs.ints.len();
            self.strgs.ints.shrink_to(4 * len + 2 * reserve);
            let len = self.strgs.atoms.len();
            self.strgs.atoms.shrink_to(4 * len + 2 * reserve);
            // Reserve.
            // let limit = 1024; // FIXME
            let limit = {
                addr::MAX - reserve
                // (1 << (con::BITS - con::tag::BITS)) - 1 - reserve
                // use self::con::int;
                // cmp::min((1 << (int::BITS - int::tag::BITS)) - 1, addr::MAX)
                //     - reserve
            };
            let mut resource = None;
            // for (strg, name) in [
            //     (&mut self.strgs.cons, "constant"),
            //     (&mut self.strgs.strs, "structure"),
            //     (&mut self.strgs.flts, "float"),
            //     (&mut self.strgs.ints, "integer"),
            //     (&mut self.strgs.atoms, "atom"),
            // ] {
            //     if strg.len() >= limit
            //         || (strg.capacity() - strg.len() < reserve
            //             && strg
            //                 .try_reserve(cmp::max(strg.len(), reserve))
            //                 .is_err())
            //     {
            //         resource = Some(name);
            //         break;
            //     }
            // }
            {
                let strg = &mut self.strgs.cons;
                if resource.is_none()
                    && (strg.len() >= limit
                        || (strg.capacity() - strg.len() < reserve
                            && strg
                                .try_reserve(cmp::max(strg.len(), reserve))
                                .is_err()))
                {
                    resource = Some("constant")
                }
            }
            {
                let strg = &mut self.strgs.strs;
                if resource.is_none()
                    && (strg.len() >= limit
                        || (strg.capacity() - strg.len() < reserve
                            && strg
                                .try_reserve(cmp::max(strg.len(), reserve))
                                .is_err()))
                {
                    resource = Some("structure")
                }
            }
            {
                use self::con::flt;

                let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1 - reserve;
                let strg = &mut self.strgs.flts;
                if resource.is_none()
                    && (strg.len() >= limit
                        || (strg.capacity() - strg.len() < reserve
                            && strg
                                .try_reserve(cmp::max(strg.len(), reserve))
                                .is_err()))
                {
                    resource = Some("float")
                }
            }
            {
                use self::con::int;

                let limit = (1 << (int::BITS - int::tag::BITS)) - 1 - reserve;
                let strg = &mut self.strgs.ints;
                if resource.is_none()
                    && (strg.len() >= limit
                        || (strg.capacity() - strg.len() < reserve
                            && strg
                                .try_reserve(cmp::max(strg.len(), reserve))
                                .is_err()))
                {
                    resource = Some("integer")
                }
            }
            {
                use self::con::atom;

                let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1 - reserve;
                let strg = &mut self.strgs.atoms;
                if resource.is_none()
                    && (strg.len() >= limit
                        || (strg.capacity() - strg.len() < reserve
                            && strg
                                .try_reserve(cmp::max(strg.len(), reserve))
                                .is_err()))
                {
                    resource = Some("atom")
                }
            }
            let Some(resource) = resource else { break };
            if forced {
                return Some(resource_err(self, resource));
            }
            forced = true;
            self.gc(true);
        }
        #[cfg(feature = "memory")]
        loop {
            // let h0 = self.heap.capacity();
            // let s0 = self.stack.capacity();
            // let t0 = self.trail.capacity();
            {
                let len = self.heap.len();
                self.heap.shrink_to(4 * len + 2 * reserve);
                let len = self.stack.len();
                self.stack.shrink_to(4 * len + 2 * reserve);
                let len = self.trail.len();
                self.trail.shrink_to(4 * len + 2 * reserve);
            }
            // let h1 = self.heap.capacity();
            // let s1 = self.stack.capacity();
            // let t1 = self.trail.capacity();
            // Reserve.
            let mut resource = None;
            let limit = addr::MAX - reserve;
            for (cells, name) in [
                (&mut self.heap, "heap"),
                (&mut self.stack, "stack"),
                (&mut self.trail, "trail"),
            ] {
                if cells.len() >= limit
                    || (cells.capacity() - cells.len() < reserve
                        && cells
                            .try_reserve(cmp::max(cells.len(), reserve))
                            .is_err())
                {
                    resource = Some(name);
                    break;
                }
            }
            if resource.is_none() && (self.oom)() {
                resource = Some("memory")
            }
            // let h2 = self.heap.capacity();
            // let s2 = self.stack.capacity();
            // let t2 = self.trail.capacity();
            /*
            if log::log_enabled!(log::Level::Debug) && (h0 != h1 || h1 != h2) {
                log::debug!(
                    "h {}  {} -> {} -> {}",
                    self.heap.len(),
                    h0,
                    h1,
                    h2
                );
            }
            if log::log_enabled!(log::Level::Debug) && (s0 != s1 || s1 != s2) {
                log::debug!(
                    "s {}  {} -> {} -> {}",
                    self.stack.len(),
                    s0,
                    s1,
                    s2
                );
            }
            if log::log_enabled!(log::Level::Debug) && (t0 != t1 || t1 != t2) {
                log::debug!(
                    "t {}  {} -> {} -> {}",
                    self.trail.len(),
                    t0,
                    t1,
                    t2
                );
            }
            // */
            let Some(resource) = resource else { break };
            if forced {
                return Some(resource_err(self, resource));
            }
            forced = true;
            self.gc(true);
        }
        None
    }

    pub fn throw(&mut self, cell: Cell) -> Pa {
        self.fail = false;
        self.regs[0] = cell;
        let throw = self.mk_atom("throw").unwrap();
        let arity = Arity::try_from(1).unwrap();
        let pi = Pi::from((throw, arity));
        match self.predicate_address(&pi) {
            Some(pa) => pa,
            None => panic!("throw/1 not implemented"),
        }
    }

    pub fn put_block(&mut self, a0: Addr) {
        let a = self.deref(a0);
        let cell = *self.store(a);
        match cell.tag() {
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                assert_eq!(c.tag(), con::Int);
                let int = unsafe { con::int::from_raw(c.value()) };
                let value = int.get_tiny().unwrap();
                assert!(value >= 0);
                let block = value as usize;
                self.block = block;
            }
            _ => unreachable!(),
        }
    }

    pub fn get_block(&mut self, a0: Addr) {
        let a = self.deref(a0);
        let int = con::Int::try_from(self.block as isize).unwrap();
        let c = con::from_int(int);
        let cell = self.store(a);
        match cell.tag() {
            cell::Ref => {
                *self.store_mut(a) = cell::from_con(c);
                self.trail(a);
            }
            cell::Con => {
                debug_assert_eq!(
                    unsafe { con::from_raw(cell.value()).tag() },
                    con::Int
                );
                self.fail = cell.value() != c.into_raw()
            }
            _ => unreachable!(),
        }
    }

    pub fn clean_block(&mut self, a0: Addr) {
        let a = self.deref(a0);
        let old_b = unsafe {
            let cell = *self.store(a);
            assert_eq!(cell.tag(), cell::Con);
            let c = con::from_raw(cell.value());
            assert_eq!(c.tag(), con::Int);
            let int = con::int::from_raw(c.value());
            let value = int.get_tiny().unwrap();
            assert!(value >= 0);
            value as usize
        };
        let b = self.b;
        let noa = unsafe {
            let cell = self.stack[b];
            let c = con::from_raw(cell.value());
            let int = con::int::from_raw(c.value());
            // int.get_tiny().unwrap() as usize
            int.value() as usize
        };
        let old_b0 = unsafe {
            let cell = self.stack[b + 1 + noa + 2];
            let c = con::from_raw(cell.value());
            let int = con::int::from_raw(c.value());
            // int.get_tiny().unwrap() as usize
            int.value() as usize
        };
        // TODO: Study this.
        if old_b0 == old_b {
            let old_noa = unsafe {
                let cell = self.stack[old_b];
                let c = con::from_raw(cell.value());
                let int = con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            };
            self.b = unsafe {
                let cell = self.stack[old_b + 1 + old_noa + 2];
                let c = con::from_raw(cell.value());
                let int = con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            };
            if self.b0 > self.b {
                self.b0 = self.b;
            }
            self.stack.truncate(b - 1);
            self.hb = {
                let b = self.b;
                if b == 0 {
                    0
                } else {
                    let noa = unsafe {
                        let cell = self.stack[b];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = con::from_raw(cell.value());
                        debug_assert_eq!(c.tag(), con::Int);
                        let int = con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    unsafe {
                        let cell = self.stack[b + 1 + noa + 5];
                        debug_assert_eq!(cell.tag(), cell::Ref);
                        let a = cell::addr::from_raw(cell.value());
                        debug_assert_eq!(a.tag(), cell::addr::Heap);
                        a.value() as usize
                    }
                }
            };
        }
        match self.b.cmp(&self.e) {
            Ordering::Less => {
                let e = self.e;
                let nop = unsafe {
                    let cell = self.stack[e + 2];
                    let c = con::from_raw(cell.value());
                    let int = con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                self.stack.truncate(e + 3 + nop)
            }
            Ordering::Greater => {
                let b = self.b;
                let noa = unsafe {
                    let cell = self.stack[b];
                    let c = con::from_raw(cell.value());
                    let int = con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                self.stack.truncate(b + 1 + noa + 7)
            }
            Ordering::Equal => (),
        }
        self.tidy_trail();
    }

    pub fn put_ball(&mut self, a0: Addr) {
        let a = self.deref(a0);
        assert!(!self.is_unbound(a));
        // let rshift = |h: usize, cell: Cell| -> Cell {
        //     match cell.tag() {
        //         cell::Ref => {
        //             let a = unsafe { addr::from_raw(cell.value()) };
        //             debug_assert_eq!(a.tag(), addr::Heap);
        //             let i = a.value() as usize + h;
        //             cell::from_ref(addr::heap(i))
        //         }
        //         cell::Con => cell,
        //         cell::Lis => {
        //             let i = cell.value() as usize + h;
        //             cell::from_lis(i)
        //         }
        //         cell::Str => {
        //             let i = cell.value() as usize + h;
        //             cell::from_str(i)
        //         }
        //     }
        // };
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
        let h = self.h;
        let deep = true;
        let cell = self.term_copy(deep, a);
        self.ball.clear();
        self.ball.extend(self.heap.drain(h..).map(|cell| lshift(h, cell)));
        self.h = h;
        let cell = lshift(h, cell);
        self.ball.push(cell);
    }

    pub fn get_ball(&mut self, a0: Addr) {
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
        // let lshift = |h: usize, cell: Cell| -> Cell {
        //     match cell.tag() {
        //         cell::Ref => {
        //             let a = unsafe { addr::from_raw(cell.value()) };
        //             debug_assert_eq!(a.tag(), addr::Heap);
        //             let i = a.value() as usize - h;
        //             cell::from_ref(addr::heap(i))
        //         }
        //         cell::Con => cell,
        //         cell::Lis => {
        //             let i = cell.value() as usize - h;
        //             cell::from_lis(i)
        //         }
        //         cell::Str => {
        //             let i = cell.value() as usize - h;
        //             cell::from_str(i)
        //         }
        //     }
        // };
        if !self.ball.is_empty() {
            let i = self.noa as usize; // TODO: Do better.
            let h = self.h;
            let len = self.ball.len() - 1;
            self.heap
                .extend(self.ball[..len].iter().map(|&cell| rshift(h, cell)));
            self.h += len;
            self.regs[i] = rshift(h, *self.ball.last().unwrap());
            self.unify(a0, addr::reg(i));
        } else {
            self.fail = true
        }
    }

    pub fn erase_ball(&mut self) {
        self.ball.clear();
        let reserve = 2 * self.regs.len();
        self.ball.shrink_to(reserve);
    }
}
