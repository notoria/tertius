#![allow(unused)]
#![allow(unused_unsafe)]
use core::cmp::Ordering;

use self::cell::con;
use super::{Insn, Pa, Raw};
// use super::{chc, ctl, cut, get, put, set, swo, uni};
use super::{pa, rg};
use crate::debug::P;
use crate::{Arity, Machine, Mode, Pi};
use crate::{addr, arity, cell};

unsafe extern "sysv64" {
    // fn _entry(_: *mut crate::machine::State);
    pub fn _entry(_: *mut Machine);
}

impl Machine {
    pub unsafe fn execute_query<'a, 'b: 'a>(
        &'a mut self,
        instructions: &'b [Insn],
    ) {
        let p = self.code.len();
        log::info!(
            "{} Query: {:?} {}",
            p,
            P(&*self, instructions),
            instructions.len()
        );
        self.code.extend(instructions.iter().copied());
        let cp = self.code.len();
        self.code.push(super::halt());
        {
            self.fail = false;
            // self.oc = self.flags.occurs_check;
            self.mode = Mode::Write;
            self.noa = 0;
            self.p = p;
            self.cp = cp;
            self.cptr = self.code.as_mut_ptr();
            self.rptr = self.regs.as_mut_ptr();
            self.hptr = self.heap.as_mut_ptr();
            self.h = self.heap.len();
            self.s = 0;
            self.hb = self.h;
            self.sptr = self.stack.as_mut_ptr();
            self.e = 0;
            self.b = 0;
            self.tptr = self.trail.as_mut_ptr();
            self.tr = self.trail.len();
        }
        // self.steps();
        // {
        //     // log::debug!("{:?}", self);
        //     let noa = core::cmp::max(self.noa as _, 8);
        //     log::debug!("{} {} {:?} {}", self.cp, self.p, self.mode, self.noa);
        //     log::debug!(
        //         "trail: {:?} {}",
        //         P(&*self, &self.trail[..]),
        //         self.trail.len()
        //     );
        //     log::debug!("regs: {:?}", P(&*self, &self.regs[..noa]));
        //     log::debug!(
        //         "heap: {:?} {} {} {}",
        //         P(&*self, &self.heap[..]),
        //         self.h,
        //         self.s,
        //         self.hb
        //     );
        //     log::debug!(
        //         "stack: {:?} {} {} {}",
        //         P(&*self, &self.stack[..]),
        //         self.e,
        //         self.b,
        //         self.b0,
        //     );
        //     log::info!("{:?}.", !self.fail);
        // }
        // No interactive backtracking.
        for _i in 0.. {
            self.execute();
            {
                // log::debug!("{:?}", self);
                let noa = core::cmp::max(self.noa as _, 8);
                log::debug!(
                    "{} {} {:?} {}",
                    self.cp,
                    self.p,
                    self.mode,
                    self.noa
                );
                log::debug!(
                    "trail: {:?} {}",
                    P(&*self, &self.trail[..]),
                    self.trail.len()
                );
                log::debug!("regs: {:?}", P(&*self, &self.regs[..noa]));
                log::debug!(
                    "heap: {:?} {} {} {}",
                    P(&*self, &self.heap[..]),
                    self.h,
                    self.s,
                    self.hb
                );
                log::debug!(
                    "stack: {:?} {} {} {}",
                    P(&*self, &self.stack[..]),
                    self.e,
                    self.b,
                    self.b0,
                );
                log::info!("{:?}.", !self.fail);
            }
            self.backtrack();
            if self.fail {
                break;
            }
        }
        self.p = super::addr::MAX as usize;
        self.cp = super::addr::MAX as usize;
        self.gc_code();
    }

    pub fn steps(&mut self) {
        loop {
            let insn = match self.code.get(self.p) {
                Some(insn) => *insn,
                None => break,
            };
            log::trace!(
                "{} {} {:?} 0b{:0width$b}",
                self.cp,
                self.p,
                P(&*self, insn),
                insn.into_raw() >> 8,
                width = (super::BITS as usize - 8)
            );
            match insn.tag0() {
                super::Halt => break,
                _ => (),
            }
            self.step();
            {
                // log::debug!("{:?}", self);
                log::debug!(
                    "{} {} {:?} {}",
                    self.cp,
                    self.p,
                    self.mode,
                    self.noa
                );
                log::debug!(
                    "trail: {:?} {}",
                    P(&*self, &self.trail[..]),
                    self.trail.len()
                );
                let noa = core::cmp::max(self.noa as _, 8);
                log::debug!("regs: {:?}", P(&*self, &self.regs[..noa]));
                log::debug!(
                    "heap: {:?} {} {} {}",
                    P(&*self, &self.heap[..]),
                    self.h,
                    self.s,
                    self.hb
                );
                log::debug!(
                    "stack: {:?} {} {} {}",
                    P(&*self, &self.stack[..]),
                    self.e,
                    self.b,
                    self.b0,
                );
                log::info!("{:?}.", !self.fail);
            }
            if log::log_enabled!(log::Level::Debug) {
                self.inspect(insn);
            }
            if self.fail {
                self.backtrack();
                if self.fail {
                    break;
                }
            }
        }
    }

    pub fn step(&mut self) {
        self.prologue();
        // unsafe { _entry(&raw mut self.state) };
        unsafe { _entry(self as _) };
        self.epilogue();
    }

    #[unsafe(no_mangle)]
    pub extern "sysv64" fn execute(&mut self) {
        use core::hint::black_box as fence;
        self.prologue();
        // unsafe { _entry(&raw mut self.state) };
        unsafe { _entry(fence(self as _)) };
        self.epilogue();
    }

    #[unsafe(no_mangle)]
    extern "sysv64" fn _log_insn(&self, insn: Insn) {
        let bits = super::tag::BITS + super::flags::BITS;
        log::trace!(
            "{} {} {:?} 0b{:0width$b}",
            self.cp,
            self.p,
            P(&*self, insn),
            insn.into_raw() >> bits,
            width = (super::BITS - bits) as usize
        );
    }

    #[unsafe(no_mangle)]
    extern "sysv64" fn _log_state(&mut self) {
        self.epilogue();
        {
            // log::debug!("{:?}", self);
            log::debug!("{} {} {:?} {}", self.cp, self.p, self.mode, self.noa);
            log::debug!(
                "trail: {:?} {}",
                P(&*self, &self.trail[..]),
                self.trail.len()
            );
            let noa = core::cmp::max(self.noa as _, 8);
            log::debug!("regs: {:?}", P(&*self, &self.regs[..noa]));
            log::debug!(
                "heap: {:?} {} {} {}",
                P(&*self, &self.heap[..]),
                self.h,
                self.s,
                self.hb
            );
            log::debug!(
                "stack: {:?} {} {} {}",
                P(&*self, &self.stack[..]),
                self.e,
                self.b,
                self.b0,
            );
            log::info!("{:?}.", !self.fail);
        }
    }

    pub(crate) fn prologue(&mut self) {
        self.cptr = self.code.as_mut_ptr();
        self.rptr = self.regs.as_mut_ptr();
        self.hptr = self.heap.as_mut_ptr();
        // self.h = self.heap.len();
        self.sptr = self.stack.as_mut_ptr();
        // self.e = ??;
        // self.b = ??;
        self.tptr = self.trail.as_mut_ptr();
        // self.tr = self.trail.len();
    }

    pub(crate) fn epilogue(&mut self) {
        unsafe {
            self.heap.set_len(self.h);
            match self.b.cmp(&self.e) {
                Ordering::Less => {
                    let e = self.e;
                    let nop = unsafe {
                        let cell = *self.stack.as_ptr().add(e + 2);
                        // let cell = self.stack[e + 2];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = cell::con::from_raw(cell.value());
                        debug_assert_eq!(c.tag(), con::Int);
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.stack.set_len(e + 3 + nop)
                }
                Ordering::Greater => {
                    let b = self.b;
                    let noa = unsafe {
                        let cell = *self.stack.as_ptr().add(b);
                        // let cell = self.stack[b];
                        debug_assert_eq!(cell.tag(), cell::Con);
                        let c = cell::con::from_raw(cell.value());
                        debug_assert_eq!(c.tag(), con::Int);
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.stack.set_len(b + 1 + noa + 7)
                }
                Ordering::Equal => self.stack.set_len(0),
            }
            self.trail.set_len(self.tr);
        }
    }

    #[cold]
    #[inline(never)]
    fn inspect(&self, insn: Insn) {
        use core::iter;

        assert!(self.h == self.heap.len());
        assert!(self.hb <= self.h);
        assert!(self.tr == self.trail.len());
        assert!(self.e == 0 || self.e < self.stack.len());
        assert!(self.b == 0 || self.b < self.stack.len());
        assert!(self.h < cell::addr::MAX);
        if self.e != 0 {
            let e = self.e;
            let cell = self.stack[e - 1];
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let name = unsafe { con::atom::from_raw(c.value()) };
            let name = name.get_tiny().unwrap();
            assert_eq!(name, "E");
        }
        if self.b != 0 {
            let b = self.b;
            let cell = self.stack[b - 1];
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let name = unsafe { con::atom::from_raw(c.value()) };
            let name = name.get_tiny().unwrap();
            assert_eq!(name, "B");
        }
        if self.b0 != 0 {
            let b0 = self.b0;
            let cell = self.stack[b0 - 1];
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let name = unsafe { con::atom::from_raw(c.value()) };
            let name = name.get_tiny().unwrap();
            assert_eq!(name, "B");
        }
        assert!(
            !self
                .heap
                .iter()
                .copied()
                .filter_map(|cell| match cell.tag() {
                    cell::Ref => Some(unsafe { addr::from_raw(cell.value()) }),
                    _ => None,
                })
                .any(|a| a.tag() != addr::Heap)
        );
        assert!(
            !self
                .strgs
                .ints
                .values
                .iter()
                .map(|(_, int)| int)
                .filter_map(prolog::Int::to_isize)
                .any(|int| cell::con::Int::try_from(int).is_ok())
        );
        assert!(
            !self
                .strgs
                .atoms
                .values
                .iter()
                .map(|(_, atom)| atom)
                .any(|atom| cell::con::Atom::try_from(&**atom).is_ok())
        );
        assert!(
            !iter::empty()
                .chain(self.regs.iter())
                .chain(self.heap.iter())
                .chain(self.stack.iter())
                .any(|&cell| {
                    let cell::Con = cell.tag() else { return false };
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    match c.tag() {
                        cell::con::Flt => {
                            let flt = unsafe { con::flt::from_raw(c.value()) };
                            self.get_flt(&flt).is_none()
                        }
                        cell::con::Int => {
                            let int = unsafe { con::int::from_raw(c.value()) };
                            let None = int.get_tiny() else { return false };
                            self.get_int(&int).is_none()
                        }
                        cell::con::Atom => {
                            let pi =
                                unsafe { cell::con::pi::from_raw(c.value()) };
                            let name = pi.name();
                            let None = name.get_tiny() else { return false };
                            self.get_atom(&name).is_none()
                        }
                    }
                })
        );
        assert!(
            !iter::empty()
                .chain(self.regs.iter().copied())
                .chain(self.heap.iter().copied())
                .chain(self.stack.iter().copied())
                .any(|cell| cell::is_marked(&cell) || cell::is_flagged(&cell))
        );
        assert!(!self.heap.iter().copied().any(|cell| {
            let cell::Con = cell.tag() else { return false };
            let c = unsafe { cell::con::from_raw(cell.value()) };
            let cell::con::Atom = c.tag() else { return false };
            let pi = unsafe { cell::con::pi::from_raw(c.value()) };
            let dot = cell::con::atom::Atom::try_from(".").unwrap();
            let (name, arity) = (pi.name(), *pi.arity());
            (name, arity) == (dot, 2)
        }));
        assert!(!self.heap.iter().copied().enumerate().any(|(i, cell)| {
            let cell::Con = cell.tag() else { return false };
            let c = unsafe { cell::con::from_raw(cell.value()) };
            let cell::con::Atom = c.tag() else { return false };
            let pi = unsafe { cell::con::pi::from_raw(c.value()) };
            *pi.arity() > 0 && self.heap[i - 1].tag() != cell::Str
        }));
        {
            let mut b = self.b;
            while b != 0 {
                let noa = unsafe {
                    let cell = self.stack[b];
                    let c = con::from_raw(cell.value());
                    let int = con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                let b_ = unsafe {
                    let cell = self.stack[b + 1 + noa + 2];
                    let c = con::from_raw(cell.value());
                    let int = con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                if b_ == 0 {
                    break;
                }
                b = b_;
            }
            if b != 0 {
                let noa = unsafe {
                    let cell = self.stack[b];
                    let c = con::from_raw(cell.value());
                    let int = con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                let tr = unsafe {
                    let cell = self.stack[b + 1 + noa + 4];
                    let c = con::from_raw(cell.value());
                    let int = con::int::from_raw(c.value());
                    // int.get_tiny().unwrap() as usize
                    int.value() as usize
                };
                assert_eq!(tr, 0);
            }
        }
        {
            use hashbrown::HashSet;
            let mut set = HashSet::new();
            self.trail.iter().for_each(|&cell| assert!(set.insert(cell)));
        }
        match insn.tag() {
            super::Ctl | super::Chc | super::SwO | super::Cut => {
                // log::debug!(
                //     "trail: {:?}",
                //     P(&*self, &self.trail[..])
                // );
                // log::debug!(
                //     "regs: {:?}",
                //     P(&*self, &self.regs[..self.noa + 1])
                // );
                // log::debug!(
                //     "heap: {:?} {}",
                //     P(&*self, &self.heap[..]),
                //     self.h
                // );
                // log::debug!(
                //     "stack: {:?} {} {}",
                //     P(&*self, &self.stack[..]),
                //     self.e,
                //     self.b
                // );
                // assert!(!iter::empty()
                //     .chain(self.regs[..self.noa].iter().copied())
                //     .chain(self.heap.iter().copied())
                //     .chain(self.stack.iter().copied())
                //     .any(|cell| cell::is_marked(&cell)
                //         || cell::is_flagged(&cell)));
                assert!(
                    !iter::empty()
                        .chain(self.regs[..self.noa as _].iter().copied())
                        .chain(self.heap.iter().copied())
                        // .chain(self.stack.iter().copied()) // Not possible.
                        .filter_map(|cell| match cell.tag() {
                            cell::Ref => {
                                let addr =
                                    unsafe { addr::from_raw(cell.value()) };
                                match addr.tag() {
                                    addr::Heap => Some(addr.value() as usize),
                                    _ => None,
                                }
                            }
                            cell::Con => None,
                            cell::Lis | cell::Str =>
                                Some(cell.value() as usize),
                        })
                        .any(|i| i >= self.h)
                );
                // assert!((0..self.h)
                //     .map(addr::heap)
                //     .all(|a| self.is_acyclic(a)));
            }
            _ => (),
        }
    }

    #[unsafe(no_mangle)]
    extern "sysv64" fn _br(&mut self, mut pa: Pa) {
        use self::cell::con::pi;
        self.epilogue();
        self.p -= 1;
        log::debug!(
            "execute_branching: {} {} {:?}",
            self.cp,
            self.p,
            crate::debug::P(&*self, pa)
        );

        let rewrite = !log::log_enabled!(log::Level::Trace);
        if let pa::Runtime = pa.tag() {
            let pi = unsafe { pi::from_raw(pa.value() as _) };
            pa = match self.runtime(rewrite, pi) {
                Some(pa) => pa,
                None => {
                    self.fail = true;
                    log::debug!("fail: {} {}", self.cp, self.p);
                    self.prologue();
                    return;
                }
            };
        }
        self.noa = *pa.arity() as _;
        #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
        {
            if let Some(pa0) = self.interrupt_handler() {
                pa = pa0;
                self.noa = *pa.arity() as _;
            }
            // pa = self.interrupt_handler(pa)
            // self.noa = *pa.arity() as _;
        }
        self.gc(false);
        // #[cfg(feature = "memory")]
        {
            if let Some(pa0) = self.memory_handler() {
                pa = pa0;
                self.noa = *pa.arity() as _;
            }
            // pa = self.memory_handler(pa);
            // self.noa = *pa.arity() as _;
        }
        // let mut once = false;
        loop {
            // 'trace: {
            //     use self::cell::con::pi;

            //     if log::log_enabled!(log::Level::Trace) {
            //         if pa.tag() == pa::Runtime {
            //             let pi = unsafe { pi::from_raw(pa.value() as _) };
            //             let (name, arity) = (pi.name(), *pi.arity());
            //             match (&*P(&*self, &name), arity) {
            //                 ("call" | "$exec", arity) if arity > 0 => (),
            //                 _ => break 'trace,
            //             }
            //         }
            //         // if _pa != pa {
            //         //     log::debug!("bad {:?} {:?}", P(&*self, _pa), P(&*self, pa));
            //         // match self.address_predicate(&_pa) {
            //         //     Some(pi) => {
            //         //         let (name, arity) = (pi.name(), *pi.arity());
            //         //         log::trace!("branch: {:?}/{}", P(&*self, name), arity);
            //         //     }
            //         //     None => {
            //         //         let (name, arity) = ("$unknown", arity::MAX);
            //         //         log::trace!("branch: {:?}/{}", name, arity);
            //         //     }
            //         // }
            //         // }
            //         match self.address_predicate(&pa) {
            //             Some(pi) => {
            //                 let (name, arity) = (pi.name(), *pi.arity());
            //                 log::trace!(
            //                     "branch: {:?}/{}",
            //                     P(&*self, name),
            //                     arity
            //                 );
            //             }
            //             None => {
            //                 let (name, arity) = ("$unknown", arity::MAX);
            //                 log::trace!("branch: {:?}/{}", name, arity);
            //             }
            //         }
            //     }
            // }
            pa = match pa.tag() {
                pa::Runtime => {
                    let pi = unsafe { pi::from_raw(pa.value() as _) };
                    match self.runtime(false, pi) {
                        Some(pa) => pa,
                        None => {
                            self.fail = true;
                            break;
                        }
                    }
                }
                pa::Function => {
                    use core::mem;

                    self.inferences += 1;
                    let func = {
                        use crate::system::Function;

                        let value = (pa.value() >> arity::BITS) as u16;
                        unsafe { mem::transmute::<u16, Function>(value) }
                    };
                    match self.function(func) {
                        None => {
                            self.p = self.cp;
                            break;
                        }
                        Some(pa) => pa,
                    }
                }
                pa::Compiled => {
                    self.inferences += 1;
                    self.p = (pa.value() >> arity::BITS) as _;
                    // debug_assert!(
                    //     self.p as isize + (pa.value() as isize >> arity::BITS)
                    //         >= 0
                    // );
                    // self.p = (self.p as isize
                    //     + (pa.value() as isize >> arity::BITS))
                    //     as usize;
                    break;
                }
            };
            self.noa = *pa.arity() as _;
        }
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use core::arch::x86_64::{_MM_HINT_T2, _mm_prefetch};
            _mm_prefetch(&self.code as *const _ as *const _, _MM_HINT_T2);
        }
        log::debug!("next: {} {}", self.cp, self.p);
        self.prologue();
    }

    #[cold]
    fn runtime(&mut self, rewrite: bool, pi: Pi) -> Option<Pa> {
        let existence_err =
            |mchn: &mut Machine, what, culprit, pi| -> cell::Cell {
                use self::cell::con::atom::Atom;
                use self::cell::con::int::Int;
                let _: Atom = what;
                let _: Pi = pi;
                let _: (_, arity::Raw) = culprit;
                let culprit = {
                    let h = mchn.h;
                    let cell0 = cell::from_str(h + 1);
                    let cell1 = {
                        let atom = Atom::try_from("/").unwrap();
                        let arity = Arity::try_from(2).unwrap();
                        let pi = Pi::from((atom, arity));
                        cell::from_pi(pi)
                    };
                    mchn.heap.extend_from_slice(&[cell0, cell1]);
                    mchn.h += 2;
                    let name: Atom = culprit.0;
                    let cell2 = cell::from_con(cell::con::from_atom(name));
                    let arity = Int::try_from(culprit.1 as isize).unwrap();
                    let cell3 = cell::from_con(cell::con::from_int(arity));
                    mchn.heap.extend_from_slice(&[cell2, cell3]);
                    mchn.h += 2;
                    cell0
                };
                mchn.existence_error(what, culprit, pi)
            };
        if let Some(pa) = self.predicate_address(&pi) {
            if rewrite {
                use super::ctl;

                let insn = self.code[self.p];
                let mut data =
                    insn.value() >> (super::tag::BITS + super::flags::BITS);
                match insn.tag0() {
                    super::Call => {
                        let pa0 = pa::runtime(pi);
                        let pa1 = unsafe {
                            let value = data & ((1 << pa::BITS) - 1);
                            pa::from_raw(value as super::Raw)
                        };
                        if pa0 == pa1 {
                            data >>= pa::BITS;
                            debug_assert_eq!(data >> rg::BITS, 0);
                            let v = unsafe {
                                let value = data & ((1 << rg::BITS) - 1);
                                // rg::from_raw(value as rg::Raw)
                                value as rg::Raw
                            };
                            // let nop = v.value();
                            let nop = v;
                            self.code[self.p] = Insn::from(ctl::call(pa, nop))
                        }
                    }
                    super::Execute => {
                        let pa0 = pa::runtime(pi);
                        let pa1 = unsafe {
                            let value = data & ((1 << pa::BITS) - 1);
                            pa::from_raw(value as super::Raw)
                        };
                        debug_assert_eq!(data >> pa::BITS, 0);
                        if pa0 == pa1 {
                            self.code[self.p] = Insn::from(ctl::execute(pa))
                        }
                    }
                    _ => (),
                }
            }
            Some(pa)
        } else {
            use crate::constants::*;
            use crate::types::flags::Unknown;

            // {
            //     // log::debug!("unknown: {:?}", P(&*self, pi));
            //     let (name, arity) = (pi.name(), *pi.arity() as usize);
            //     let name = &*P(&*self, &name);
            //     let solve = match name {
            //         "call" if arity > 0 => true,
            //         "," | ";" | "->" if arity == 2 => true,
            //         _ => false,
            //     };
            //     if solve {
            //         use alloc::vec::Vec;

            //         let h = self.h;
            //         let cell = cell::from_str(h + 1);
            //         let mut cells = Vec::with_capacity(arity);
            //         for a0 in (0..arity).map(addr::reg) {
            //             let a0 = self.deref(a0);
            //             let cell = self.store(a0);
            //             let cell = match cell.tag() {
            //                 cell::Ref => {
            //                     let a = unsafe { addr::from_raw(cell.value()) };
            //                     match a.tag() {
            //                         addr::Reg => unreachable!(),
            //                         addr::Heap => *cell,
            //                         addr::Stack => {
            //                             let h = self.h;
            //                             let addr = addr::heap(h);
            //                             let cell = cell::from_ref(addr);
            //                             self.heap.push(cell);
            //                             self.h += 1;
            //                             self.bind(a, addr);
            //                             cell
            //                         }
            //                     }
            //                 }
            //                 _ => *cell,
            //             };
            //             cells.push(cell);
            //         }
            //         self.heap.extend_from_slice(&[cell, cell::from_pi(pi)]);
            //         self.heap.extend(cells);
            //         self.h += 2 + arity;
            //         self.regs[0] = cell;
            //         let name = self.mk_atom("$solve").unwrap();
            //         let arity = Arity::try_from(1).unwrap();
            //         let pi = Pi::from((name, arity));
            //         match self.predicate_address(&pi) {
            //             Some(pa) => return Some(pa),
            //             None => panic!("'$solve'/1 not implemented"),
            //         }
            //     } else {
            //         match self.flags.unknown {
            //             Unknown::Error => {
            //                 let what = self.mk_atom("procedure").unwrap();
            //                 let culprit = (pi.name(), *pi.arity());
            //                 let pi = match self.code_pi(self.p) {
            //                     Some(pi) => pi,
            //                     None => {
            //                         let call = self.mk_atom("call").unwrap();
            //                         let arity = Arity::try_from(1).unwrap();
            //                         Pi::from((call, arity))
            //                     }
            //                 };
            //                 let cell = existence_err(self, what, culprit, pi);
            //                 Some(self.throw(cell))
            //             }
            //             Unknown::Warn => {
            //                 log::warn!("unknown procedure {:?}", P(&*self, pi));
            //                 None
            //             }
            //             Unknown::Fail => None,
            //         }
            //     }
            // }
            match self.meta_call(pi) {
                Ok(pi) => {
                    let (name, arity) = (pi.name(), *pi.arity() as usize);
                    match name.get_tiny() {
                        Some("!") if arity == 0 => {
                            let name = self.mk_atom("true").unwrap();
                            let arity = Arity::try_from(0).unwrap();
                            let pi = Pi::from((name, arity));
                            return Some(self.predicate_address(&pi).unwrap());
                        }
                        Some("," | ";" | "->") if arity == 2 => {
                            let h = self.h;
                            let cell = cell::from_str(h + 1);
                            self.heap.extend_from_slice(&[
                                cell,
                                cell::from_pi(pi),
                                self.regs[0],
                                self.regs[1],
                            ]);
                            self.h += 2 + arity;
                            self.regs[2] = cell;
                            match self.is_body(addr::reg(2)) {
                                Ok(valid) => {
                                    if !valid {
                                        let name =
                                            self.mk_atom("call").unwrap();
                                        let arity = Arity::try_from(1).unwrap();
                                        let pi = Pi::from((name, arity));
                                        let ty =
                                            self.mk_atom("callable").unwrap();
                                        let cell =
                                            self.type_error(ty, cell, pi);
                                        return Some(self.throw(cell));
                                        // self.fail = true;
                                        // return None
                                    }
                                }
                                Err(cell) => return Some(self.throw(cell)),
                            }
                            let name = self.mk_atom("$solve").unwrap();
                            let arity = Arity::try_from(1).unwrap();
                            let pi = Pi::from((name, arity));
                            self.regs[0] = cell;
                            match self.predicate_address(&pi) {
                                Some(pa) => return Some(pa),
                                None => panic!("'$solve'/1 not implemented"),
                            }
                            // self.heap.truncate(h);
                            // self.h = h;
                        }
                        _ => {
                            let name = &*P(&*self, &name);
                            match (name, arity) {
                                ("call" | "$exec", arity) if arity > 0 => {
                                    let a = self.deref(addr::reg(0));
                                    let cell = *self.store(a);
                                    let ty = self.mk_atom("callable").unwrap();
                                    let cell = self.type_error(ty, cell, pi);
                                    return Some(self.throw(cell));
                                    // self.fail = true;
                                    // return None
                                }
                                _ => (),
                            }
                        }
                    }
                    // log::debug!("meta_call: {:?}", P(&*self, pi));
                    match self.predicate_address(&pi) {
                        Some(pa) => Some(pa),
                        None => match self.flags.unknown {
                            Unknown::Error => {
                                let what = self.mk_atom("procedure").unwrap();
                                let culprit = (pi.name(), *pi.arity());
                                let pi = match self.code_pi(self.p) {
                                    Some(pi) => pi,
                                    None => {
                                        let call =
                                            self.mk_atom("call").unwrap();
                                        let arity = Arity::try_from(1).unwrap();
                                        Pi::from((call, arity))
                                    }
                                };
                                let cell =
                                    existence_err(self, what, culprit, pi);
                                Some(self.throw(cell))
                            }
                            Unknown::Warn => {
                                log::warn!(
                                    "unknown procedure {:?}",
                                    P(&*self, pi)
                                );
                                // let fail = self.mk_atom("false").unwrap();
                                // let arity = Arity::try_from(0).unwrap();
                                // pa::runtime(Pi::from((fail, arity)))
                                self.fail = true;
                                None
                            }
                            Unknown::Fail => {
                                // let fail = self.mk_atom("false").unwrap();
                                // let arity = Arity::try_from(0).unwrap();
                                // pa::runtime(Pi::from((fail, arity)))
                                self.fail = true;
                                None
                            }
                        },
                    }
                }
                Err(cell) => Some(self.throw(cell)),
            }
        }
    }

    #[unsafe(no_mangle)]
    extern "sysv64" fn execute_swoc(&mut self, n: usize, t: usize) {
        self.epilogue();
        self.p -= 1;
        let a = self.deref(addr::reg(n));
        let c = unsafe { cell::con::from_raw(self.store(a).value()) };
        match self.strgs.cons.values[t].1.get(&c) {
            Some(l) => self.p += (*l) as usize,
            None => self.fail = true,
        }
        self.prologue();
    }

    #[unsafe(no_mangle)]
    extern "sysv64" fn execute_swos(&mut self, n: usize, t: usize) {
        self.epilogue();
        self.p -= 1;
        let a = self.deref(addr::reg(n));
        let i = self.store(a).value() as usize;
        let cell = self.heap[i];
        debug_assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { cell::con::from_raw(cell.value()) };
        debug_assert_eq!(c.tag(), cell::con::Atom);
        let pi = unsafe { cell::con::pi::from_raw(c.value()) };
        match self.strgs.strs.values[t].1.get(&pi) {
            Some(l) => self.p += (*l) as usize,
            None => self.fail = true,
        }
        self.prologue();
    }
}
