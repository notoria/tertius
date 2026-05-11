#![allow(unused_unsafe)]
use core::cmp::Ordering;

use self::cell::con;
use super::{Insn, Pa, Raw};
// use super::{chc, ctl, cut, get, put, set, swo, uni};
use super::{pa, rg};
use crate::debug::P;
use crate::{Arity, Machine, Mode, Pi};
use crate::{addr, arity, cell};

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
            self.mode = Mode::Write;
            self.noa = 0;
            self.p = p;
            self.cp = cp;
            self.s = 0;
            self.hb = self.h;
            self.e = 0;
            self.b = 0;
        }
        // No interactive backtracking.
        for _i in 0.. {
            self.execute();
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
            self.backtrack();
            if self.fail {
                break;
            }
        }
        self.p = super::addr::MAX as usize;
        self.cp = super::addr::MAX as usize;
        self.gc_code();
    }

    // pub fn execute(&mut self) {
    //     unsafe {
    //         let ptr = self.code.as_ptr().add(self.p);
    //         execute(self, ptr) // naked
    //     }
    // }
    pub fn execute(&mut self) {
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
        loop {
            let insn = unsafe { *self.code.get_unchecked(self.p) };
            // let insn = match self.code.get(self.p) {
            //     Some(insn) => *insn,
            //     None => break,
            // };
            log::trace!(
                "{} {} {:?} 0b{:0width$b}",
                self.cp,
                self.p,
                P(&*self, insn),
                insn.into_raw() >> 8,
                width = (super::BITS as usize - 8)
            );
            // Possible branch table (branchless?).
            let mut data =
                insn.value() >> (super::tag::BITS + super::flags::BITS);
            match insn.tag0() {
                super::Halt => {
                    self.p += 1;
                    break;
                }
                // Put 7
                super::PutVariable => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    match v.tag() {
                        rg::X => {
                            let h = self.h;
                            let cell = cell::from_ref(addr::heap(h));
                            self.heap.push(cell);
                            self.regs[n] = cell;
                            self.regs[i] = cell;
                            self.h += 1
                        }
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            let cell = cell::from_ref(addr::stack(e + 3 + n));
                            self.stack[e + 3 + n] = cell;
                            self.regs[i] = cell
                        }
                    }
                    self.p += 1
                }
                super::PutValue => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    match v.tag() {
                        rg::X => self.regs[i] = self.regs[n],
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            self.regs[i] = self.stack[e + 3 + n]
                        }
                    }
                    self.p += 1
                }
                super::PutUnsafeValue => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    debug_assert_eq!(v.tag(), rg::Y);
                    let n = v.value() as usize;
                    let e = self.e;
                    debug_assert!(e != 0);
                    let addr = self.deref(addr::stack(e + 3 + n));
                    let j = addr.value() as usize;
                    match addr.tag() {
                        addr::Stack if j >= e => {
                            let cell = self.stack[j];
                            match cell.tag() {
                                cell::Ref => {
                                    let h = self.h;
                                    let a = addr::heap(h);
                                    let cell = cell::from_ref(a);
                                    self.heap.push(cell);
                                    self.bind(addr, a);
                                    self.regs[i] = cell;
                                    self.h += 1
                                }
                                _ => self.regs[i] = cell,
                            }
                        }
                        _ => self.regs[i] = *self.store(addr),
                    }
                    self.p += 1
                }
                super::PutStructure => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> cell::con::pi::BITS, 0);
                    let pi = unsafe {
                        let value = data & ((1 << cell::con::pi::BITS) - 1);
                        cell::con::pi::from_raw(value as cell::Raw)
                    };
                    let h = self.h;
                    let cell = cell::from_str(h + 1);
                    self.heap.extend_from_slice(&[cell, cell::from_pi(pi)]);
                    self.regs[i] = cell;
                    self.h += 2;
                    self.p += 1
                }
                super::PutList => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data, 0);
                    let h = self.h;
                    self.regs[i] = cell::from_lis(h);
                    self.p += 1
                }
                super::PutConstant => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> cell::con::BITS, 0);
                    let c = unsafe {
                        let value = data & ((1 << cell::con::BITS) - 1);
                        cell::con::from_raw(value as cell::Raw)
                    };
                    self.regs[i] = cell::from_con(c);
                    self.p += 1
                }
                // Get 6
                super::GetVariable => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    match v.tag() {
                        rg::X => self.regs[n] = self.regs[i],
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            let cell = self.regs[i];
                            if cell.tag() != cell::Con && self.b > self.e {
                                self.trail(addr::stack(e + 3 + n))
                            }
                            self.stack[e + 3 + n] = cell
                        }
                    }
                    self.p += 1
                }
                super::GetValue => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let a = match v.tag() {
                        rg::X => addr::reg(n),
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            addr::stack(e + 3 + n)
                        }
                    };
                    self.unify(a, addr::reg(i));
                    self.p += 1
                }
                super::GetStructure => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> cell::con::pi::BITS, 0);
                    let pi0 = unsafe {
                        let value = data & ((1 << cell::con::pi::BITS) - 1);
                        cell::con::pi::from_raw(value as cell::Raw)
                    };
                    let addr = self.deref(addr::reg(i));
                    let cell = *self.store(addr);
                    match cell.tag() {
                        cell::Ref => {
                            let h = self.h;
                            self.heap.extend_from_slice(&[
                                cell::from_str(h + 1),
                                cell::from_pi(pi0),
                            ]);
                            self.bind(addr, addr::heap(h));
                            self.h += 2;
                            self.mode = Mode::Write;
                        }
                        cell::Str => {
                            let i = cell.value() as usize;
                            let cell = self.heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c =
                                unsafe { cell::con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), cell::con::Atom);
                            if c.value() == pi0.into_raw() {
                                self.s = i + 1;
                                self.mode = Mode::Read;
                            } else {
                                self.fail = true
                            }
                        }
                        _ => self.fail = true,
                    }
                    self.p += 1
                }
                super::GetList => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data, 0);
                    let addr = self.deref(addr::reg(i));
                    let cell = *self.store(addr);
                    match cell.tag() {
                        cell::Ref => {
                            let h = self.h;
                            self.heap.push(cell::from_lis(h + 1));
                            self.bind(addr, addr::heap(h));
                            self.h += 1;
                            self.mode = Mode::Write;
                        }
                        cell::Lis => {
                            let i = cell.value() as usize;
                            self.s = i;
                            self.mode = Mode::Read;
                        }
                        _ => self.fail = true,
                    }
                    self.p += 1
                }
                super::GetConstant => {
                    let i = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    debug_assert_eq!(data >> cell::con::BITS, 0);
                    let c = unsafe {
                        let value = data & ((1 << cell::con::BITS) - 1);
                        cell::con::from_raw(value as cell::Raw)
                    };
                    let addr = self.deref(addr::reg(i));
                    let cell = *self.store(addr);
                    match cell.tag() {
                        cell::Ref => {
                            *self.store_mut(addr) = cell::from_con(c);
                            self.trail(addr);
                        }
                        cell::Con => self.fail = cell.value() != c.into_raw(),
                        _ => self.fail = true,
                    }
                    self.p += 1
                }
                // Set 5
                super::SetVariable => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let h = self.h;
                    let cell = cell::from_ref(addr::heap(h));
                    self.heap.push(cell);
                    match v.tag() {
                        rg::X => self.regs[n] = cell,
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            if self.b > self.e {
                                self.trail(addr::stack(e + 3 + n))
                            }
                            self.stack[e + 3 + n] = cell
                        }
                    }
                    self.h += 1;
                    self.p += 1
                }
                super::SetValue => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let cell = match v.tag() {
                        rg::X => self.regs[n],
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            self.stack[e + 3 + n]
                        }
                    };
                    self.heap.push(cell);
                    self.h += 1;
                    self.p += 1
                }
                super::SetLocalValue => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let a = match v.tag() {
                        rg::X => addr::reg(n),
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            addr::stack(e + 3 + n)
                        }
                    };
                    let addr = self.deref(a);
                    let h = self.h;
                    if addr < addr::heap(h) {
                        let i = addr.value() as usize;
                        let cell = match addr.tag() {
                            addr::Reg => self.regs[i],
                            addr::Heap => self.heap[i],
                            _ => unreachable!(),
                        };
                        self.heap.push(cell);
                    } else {
                        let a = addr::heap(h);
                        self.heap.push(cell::from_ref(a));
                        self.bind(addr, a);
                    }
                    self.h += 1;
                    self.p += 1
                }
                super::SetConstant => {
                    debug_assert_eq!(data >> cell::con::BITS, 0);
                    let c = unsafe {
                        let value = data & ((1 << cell::con::BITS) - 1);
                        cell::con::from_raw(value as cell::Raw)
                    };
                    self.heap.push(cell::from_con(c));
                    self.h += 1;
                    self.p += 1
                }
                super::SetVoid => {
                    debug_assert_eq!(data >> arity::BITS, 0);
                    let n = (data & ((1 << arity::BITS) - 1)) as arity::Raw
                        as usize;
                    debug_assert!(n <= arity::MAX as usize);
                    let h = self.h;
                    self.heap.extend(
                        (h..).take(n).map(addr::heap).map(cell::from_ref),
                    );
                    self.h += n;
                    self.p += 1
                }
                // Unify 5
                super::UnifyVariable => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    match self.mode {
                        Mode::Read => {
                            let s = self.s;
                            let cell = self.heap[s];
                            match v.tag() {
                                rg::X => self.regs[n] = cell,
                                rg::Y => {
                                    let e = self.e;
                                    debug_assert!(e != 0);
                                    if cell.tag() != cell::Con
                                        && self.b > self.e
                                    {
                                        self.trail(addr::stack(e + 3 + n))
                                    }
                                    self.stack[e + 3 + n] = cell
                                }
                            }
                        }
                        Mode::Write => {
                            let h = self.h;
                            let cell = cell::from_ref(addr::heap(h));
                            self.heap.push(cell);
                            match v.tag() {
                                rg::X => self.regs[n] = cell,
                                rg::Y => {
                                    let e = self.e;
                                    debug_assert!(e != 0);
                                    if self.b > self.e {
                                        self.trail(addr::stack(e + 3 + n))
                                    }
                                    self.stack[e + 3 + n] = cell
                                }
                            }
                            self.h += 1;
                        }
                    }
                    self.s += 1;
                    self.p += 1
                }
                super::UnifyValue => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    match self.mode {
                        Mode::Read => {
                            let s = self.s;
                            let a = match v.tag() {
                                rg::X => addr::reg(n),
                                rg::Y => {
                                    let e = self.e;
                                    debug_assert!(e != 0);
                                    addr::stack(e + 3 + n)
                                }
                            };
                            self.unify(a, addr::heap(s))
                        }
                        Mode::Write => {
                            // occurs-check
                            {
                                match v.tag() {
                                    rg::X => {
                                        let h = self.h;
                                        let a = addr::heap(h);
                                        self.heap.push(cell::from_ref(a));
                                        self.bind(addr::reg(n), a);
                                    }
                                    rg::Y => {
                                        let e = self.e;
                                        debug_assert!(e != 0);
                                        let cell = self.stack[e + 3 + n];
                                        self.heap.push(cell);
                                    }
                                }
                                // let h = self.h;
                                // let a = addr::heap(h);
                                // if addr < a {
                                //     self.heap.push(cell::from_ref(a));
                                //     self.bind(addr, a);
                                // } else {
                                //     let cell = *self.store(addr);
                                //     self.heap.push(cell);
                                // }
                            }
                            // {
                            //     let cell = match v.tag() {
                            //         rg::X => self.regs[n],
                            //         rg::Y => {
                            //             let e = self.e;
                            //             debug_assert!(e != 0);
                            //             self.stack[e + 3 + n]
                            //         }
                            //     };
                            //     self.heap.push(cell);
                            // }
                            self.h += 1;
                        }
                    }
                    self.s += 1;
                    self.p += 1
                }
                super::UnifyLocalValue => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let a = match v.tag() {
                        rg::X => addr::reg(n),
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            addr::stack(e + 3 + n)
                        }
                    };
                    match self.mode {
                        Mode::Read => {
                            let s = self.s;
                            self.unify(a, addr::heap(s))
                        }
                        Mode::Write => {
                            let addr = self.deref(a);
                            let h = self.h;
                            if addr < addr::heap(h) {
                                // occurs-check
                                {
                                    let a = addr::heap(h);
                                    self.heap.push(cell::from_ref(a));
                                    self.bind(addr, a);
                                }
                                // {
                                //     let i = addr.value() as usize;
                                //     let cell = match addr.tag() {
                                //         addr::Reg => self.regs[i],
                                //         addr::Heap => self.heap[i],
                                //         _ => unreachable!(),
                                //     };
                                //     self.heap.push(cell);
                                // }
                            } else {
                                let a = addr::heap(h);
                                self.heap.push(cell::from_ref(a));
                                self.bind(addr, a);
                            }
                            self.h += 1;
                        }
                    }
                    self.s += 1;
                    self.p += 1
                }
                super::UnifyConstant => {
                    debug_assert_eq!(data >> cell::con::BITS, 0);
                    let c = unsafe {
                        let value = data & ((1 << cell::con::BITS) - 1);
                        cell::con::from_raw(value as cell::Raw)
                    };
                    match self.mode {
                        Mode::Read => {
                            let s = self.s;
                            let addr = self.deref(addr::heap(s));
                            let cell = *self.store(addr);
                            match cell.tag() {
                                cell::Ref => {
                                    *self.store_mut(addr) = cell::from_con(c);
                                    self.trail(addr);
                                }
                                cell::Con => {
                                    self.fail = cell.value() != c.into_raw()
                                }
                                cell::Lis | cell::Str => self.fail = true,
                            }
                        }
                        Mode::Write => {
                            self.heap.push(cell::from_con(c));
                            self.h += 1;
                        }
                    }
                    self.s += 1;
                    self.p += 1
                }
                super::UnifyVoid => {
                    debug_assert_eq!(data >> arity::BITS, 0);
                    let n = (data & ((1 << arity::BITS) - 1)) as arity::Raw
                        as usize;
                    debug_assert!(n <= arity::MAX as usize);
                    match self.mode {
                        Mode::Read => self.s += n,
                        Mode::Write => {
                            let h = self.h;
                            self.heap.extend(
                                (h..)
                                    .take(n)
                                    .map(addr::heap)
                                    .map(cell::from_ref),
                            );
                            self.h += n
                        }
                    }
                    self.p += 1
                }
                // Control 6
                super::Allocate => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        // rg::from_raw(value as rg::Raw)
                        value as rg::Raw
                    };
                    // let nop = v.value() as usize;
                    let nop = v as usize;
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    if 1 + self.stack.len() + 3 + nop + 2 * self.regs.len()
                        > cell::con::int::tiny::MAX as usize
                    {
                        use crate::constants::*;

                        let pi = match self.code_pi(self.p) {
                            Some(pi) => pi,
                            None => {
                                let call = self.mk_atom("call").unwrap();
                                let arity = Arity::try_from(1).unwrap();
                                Pi::from((call, arity))
                            }
                        };
                        if 1 + self.stack.len() + 3 + self.regs.len()
                            > cell::con::int::tiny::MAX as usize
                        {
                            // self.system_error("stack_overflow", pi);
                            panic!("Stack overflow");
                        }
                        if self.ball.is_empty() {
                            let resource = self.mk_atom("stack").unwrap();
                            let cell = self.resource_error(resource, pi);
                            let pa = self.throw(cell);
                            unsafe { self.execute_branching(pa) };
                            return;
                        }
                    }
                    let cell = {
                        use self::cell::con::Atom;

                        let atom = Atom::try_from("E").unwrap();
                        cell::from_con(cell::con::from_atom(atom))
                    };
                    self.stack.push(cell);
                    let e = self.stack.len();
                    self.stack.extend_from_slice(&[
                        cell::from_con(con(self.e)),
                        cell::from_con(con(self.cp)),
                        cell::from_con(con(nop)),
                    ]);
                    self.stack.extend(
                        (e + 3..)
                            .take(nop)
                            .map(addr::stack)
                            .map(cell::from_ref),
                    );
                    self.e = e;
                    self.p += 1;
                }
                super::Deallocate => {
                    debug_assert_eq!(data, 0);
                    let e = self.e;
                    debug_assert!(e != 0);
                    self.e = unsafe {
                        let cell = self.stack[e];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.cp = unsafe {
                        let cell = self.stack[e + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    if self.b < e {
                        self.stack.truncate(e - 1);
                    }
                    /* Delay
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    // self.tidy_trail();
                    // */
                    self.p += 1;
                }
                super::Call => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    let pa = unsafe {
                        let value = data & ((1 << pa::BITS) - 1);
                        pa::from_raw(value as super::Raw)
                    };
                    data >>= pa::BITS;
                    debug_assert_eq!(data >> rg::BITS, 0);
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        // rg::from_raw(value as rg::Raw)
                        value as rg::Raw
                    };
                    // let nop0 = v.value() as usize;
                    let nop0 = v as usize;
                    if self.b < self.e {
                        let e = self.e;
                        let nop = unsafe {
                            let cell = self.stack[e + 2];
                            let c = cell::con::from_raw(cell.value());
                            let int = cell::con::int::from_raw(c.value());
                            // int.get_tiny().unwrap() as usize
                            int.value() as usize
                        };
                        debug_assert!(
                            nop0 <= nop,
                            "{} {} p: {}",
                            nop0,
                            nop,
                            self.p
                        );
                        self.stack[e + 2] = cell::from_con(con(nop0));
                        match self.b.cmp(&self.e) {
                            Ordering::Less => {
                                let e = self.e;
                                let nop = unsafe {
                                    let cell = self.stack[e + 2];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
                                    // int.get_tiny().unwrap() as usize
                                    int.value() as usize
                                };
                                self.stack.truncate(e + 3 + nop)
                            }
                            Ordering::Greater => {
                                let b = self.b;
                                let noa = unsafe {
                                    let cell = self.stack[b];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
                                    // int.get_tiny().unwrap() as usize
                                    int.value() as usize
                                };
                                self.stack.truncate(b + 1 + noa + 7)
                            }
                            Ordering::Equal => (),
                        }
                    }
                    self.cp = self.p + 1;
                    // self.noa = pa.arity() as _;
                    unsafe { self.execute_branching(pa) }
                }
                super::Execute => {
                    debug_assert_eq!(data >> pa::BITS, 0);
                    let pa = unsafe {
                        let value = data & ((1 << pa::BITS) - 1);
                        pa::from_raw(value as super::Raw)
                    };
                    // self.noa = pa.arity() as _;
                    unsafe { self.execute_branching(pa) }
                }
                super::Return => {
                    debug_assert_eq!(data, 0);
                    self.fail = true
                }
                super::Proceed => {
                    debug_assert_eq!(data, 0);
                    self.p = self.cp
                }
                // Choice 6
                super::TryMeElse => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    debug_assert_eq!(data >> super::addr::BITS, 0);
                    let l = {
                        let value = data & ((1 << super::addr::BITS) - 1);
                        value as Raw as usize
                    };
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    if 1 + self.stack.len()
                        + 1
                        + self.noa as usize
                        + 2 * self.regs.len()
                        + 7
                        > cell::con::int::tiny::MAX as usize
                    {
                        use crate::constants::*;

                        let pi = match self.code_pi(self.p) {
                            Some(pi) => pi,
                            None => {
                                let call = self.mk_atom("call").unwrap();
                                let arity = Arity::try_from(1).unwrap();
                                Pi::from((call, arity))
                            }
                        };
                        if 1 + self.stack.len() + 1 + self.regs.len() + 7
                            > cell::con::int::tiny::MAX as usize
                        {
                            // self.system_error("stack_overflow", pi);
                            panic!("Stack overflow");
                        }
                        if self.ball.is_empty() {
                            let resource = self.mk_atom("stack").unwrap();
                            let cell = self.resource_error(resource, pi);
                            let pa = self.throw(cell);
                            unsafe { self.execute_branching(pa) };
                            return;
                        }
                    }
                    let cell = {
                        use self::cell::con::Atom;

                        let atom = Atom::try_from("B").unwrap();
                        cell::from_con(cell::con::from_atom(atom))
                    };
                    self.stack.push(cell);
                    let b = self.stack.len();
                    self.stack.push(cell::from_con(con(self.noa as _)));
                    self.stack.extend_from_slice(&self.regs[..self.noa as _]);
                    self.stack.extend_from_slice(&[
                        cell::from_con(con(self.e)),
                        cell::from_con(con(self.cp)),
                        cell::from_con(con(self.b)),
                        cell::from_con(con(self.p + l)),
                        cell::from_con(con(self.tr)),
                        cell::from_ref(addr::heap(self.h)),
                        cell::from_con(con(self.b0)),
                    ]);
                    self.b = b;
                    self.hb = self.h;
                    self.p += 1;
                }
                super::RetryMeElse => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    debug_assert_eq!(data >> super::addr::BITS, 0);
                    self.inferences += 1;
                    let l = {
                        let value = data & ((1 << super::addr::BITS) - 1);
                        value as Raw as usize
                    };
                    let b = self.b;
                    self.noa = unsafe {
                        let cell = self.stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as arity::Raw
                    };
                    let noa = self.noa as _;
                    self.regs[..noa]
                        .copy_from_slice(&self.stack[b + 1..][..noa]);
                    self.e = unsafe {
                        let cell = self.stack[b + 1 + noa];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.cp = unsafe {
                        let cell = self.stack[b + 1 + noa + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.stack[b + 1 + noa + 3] =
                        cell::from_con(con(self.p + l));
                    let tr = unsafe {
                        let cell = self.stack[b + 1 + noa + 4];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.unwind_trail(tr, self.tr);
                    self.tr = tr;
                    self.trail.truncate(tr);
                    self.h = unsafe {
                        let cell = self.stack[b + 1 + noa + 5];
                        debug_assert_eq!(cell.tag(), cell::Ref);
                        let a = cell::addr::from_raw(cell.value());
                        debug_assert_eq!(a.tag(), addr::Heap);
                        a.value() as usize
                    };
                    self.heap.truncate(self.h);
                    self.hb = self.h;
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    self.p += 1;
                }
                super::TrustMe => {
                    debug_assert_eq!(data, 0);
                    self.inferences += 1;
                    let b = self.b;
                    self.noa = unsafe {
                        let cell = self.stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as arity::Raw
                    };
                    let noa = self.noa as _;
                    self.regs[..noa]
                        .copy_from_slice(&self.stack[b + 1..][..noa]);
                    self.e = unsafe {
                        let cell = self.stack[b + 1 + noa];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.cp = unsafe {
                        let cell = self.stack[b + 1 + noa + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    let tr = unsafe {
                        let cell = self.stack[b + 1 + noa + 4];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.unwind_trail(tr, self.tr);
                    self.tr = tr;
                    self.trail.truncate(tr);
                    self.h = unsafe {
                        let cell = self.stack[b + 1 + noa + 5];
                        debug_assert_eq!(cell.tag(), cell::Ref);
                        let a = cell::addr::from_raw(cell.value());
                        debug_assert_eq!(a.tag(), addr::Heap);
                        a.value() as usize
                    };
                    self.heap.truncate(self.h);
                    self.b = unsafe {
                        let cell = self.stack[b + 1 + noa + 2];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.stack.truncate(b - 1);
                    self.hb = {
                        let b = self.b;
                        if b == 0 {
                            0
                        } else {
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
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
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    self.p += 1;
                }
                super::Try => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    debug_assert_eq!(data >> super::addr::BITS, 0);
                    let l = {
                        let value = data & ((1 << super::addr::BITS) - 1);
                        value as Raw as usize
                    };
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    if 1 + self.stack.len()
                        + 1
                        + self.noa as usize
                        + 2 * self.regs.len()
                        + 7
                        > cell::con::int::tiny::MAX as usize
                    {
                        use crate::constants::*;

                        let pi = match self.code_pi(self.p) {
                            Some(pi) => pi,
                            None => {
                                let call = self.mk_atom("call").unwrap();
                                let arity = Arity::try_from(1).unwrap();
                                Pi::from((call, arity))
                            }
                        };
                        if 1 + self.stack.len() + 1 + self.regs.len() + 7
                            > cell::con::int::tiny::MAX as usize
                        {
                            // self.system_error("stack_overflow", pi);
                            panic!("Stack overflow");
                        }
                        if self.ball.is_empty() {
                            let resource = self.mk_atom("stack").unwrap();
                            let cell = self.resource_error(resource, pi);
                            let pa = self.throw(cell);
                            unsafe { self.execute_branching(pa) };
                            return;
                        }
                    }
                    let cell = {
                        use self::cell::con::Atom;

                        let atom = Atom::try_from("B").unwrap();
                        cell::from_con(cell::con::from_atom(atom))
                    };
                    self.stack.push(cell);
                    let b = self.stack.len();
                    self.stack.push(cell::from_con(con(self.noa as _)));
                    self.stack.extend_from_slice(&self.regs[..self.noa as _]);
                    self.stack.extend_from_slice(&[
                        cell::from_con(con(self.e)),
                        cell::from_con(con(self.cp)),
                        cell::from_con(con(self.b)),
                        cell::from_con(con(self.p + 1)),
                        cell::from_con(con(self.tr)),
                        cell::from_ref(addr::heap(self.h)),
                        cell::from_con(con(self.b0)),
                    ]);
                    self.b = b;
                    self.hb = self.h;
                    self.p += l;
                }
                super::Retry => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    debug_assert_eq!(data >> super::addr::BITS, 0);
                    self.inferences += 1;
                    let l = {
                        let value = data & ((1 << super::addr::BITS) - 1);
                        value as Raw as usize
                    };
                    let b = self.b;
                    self.noa = unsafe {
                        let cell = self.stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as arity::Raw
                    };
                    let noa = self.noa as _;
                    self.regs[..noa]
                        .copy_from_slice(&self.stack[b + 1..][..noa]);
                    self.e = unsafe {
                        let cell = self.stack[b + 1 + noa];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.cp = unsafe {
                        let cell = self.stack[b + 1 + noa + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.stack[b + 1 + noa + 3] =
                        cell::from_con(con(self.p + 1));
                    let tr = unsafe {
                        let cell = self.stack[b + 1 + noa + 4];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.unwind_trail(tr, self.tr);
                    self.tr = tr;
                    self.trail.truncate(tr);
                    self.h = unsafe {
                        let cell = self.stack[b + 1 + noa + 5];
                        debug_assert!(cell.tag() == cell::Ref);
                        let a = cell::addr::from_raw(cell.value());
                        debug_assert_eq!(a.tag(), addr::Heap);
                        a.value() as usize
                    };
                    self.heap.truncate(self.h);
                    self.hb = self.h;
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    self.p += l;
                }
                super::Trust => {
                    debug_assert_eq!(data >> super::addr::BITS, 0);
                    self.inferences += 1;
                    let l = {
                        let value = data & ((1 << super::addr::BITS) - 1);
                        value as Raw as usize
                    };
                    let b = self.b;
                    self.noa = unsafe {
                        let cell = self.stack[b];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as arity::Raw
                    };
                    let noa = self.noa as _;
                    self.regs[..noa]
                        .copy_from_slice(&self.stack[b + 1..][..noa]);
                    self.e = unsafe {
                        let cell = self.stack[b + 1 + noa];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.cp = unsafe {
                        let cell = self.stack[b + 1 + noa + 1];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    let tr = unsafe {
                        let cell = self.stack[b + 1 + noa + 4];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.unwind_trail(tr, self.tr);
                    self.tr = tr;
                    self.trail.truncate(tr);
                    self.h = unsafe {
                        let cell = self.stack[b + 1 + noa + 5];
                        debug_assert_eq!(cell.tag(), cell::Ref);
                        let a = cell::addr::from_raw(cell.value());
                        debug_assert_eq!(a.tag(), addr::Heap);
                        a.value() as usize
                    };
                    self.heap.truncate(self.h);
                    self.b = unsafe {
                        let cell = self.stack[b + 1 + noa + 2];
                        let c = cell::con::from_raw(cell.value());
                        let int = cell::con::int::from_raw(c.value());
                        // int.get_tiny().unwrap() as usize
                        int.value() as usize
                    };
                    self.stack.truncate(b - 1);
                    self.hb = {
                        let b = self.b;
                        if b == 0 {
                            0
                        } else {
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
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
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let nop = unsafe {
                                let cell = self.stack[e + 2];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(e + 3 + nop)
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let noa = unsafe {
                                let cell = self.stack[b];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = cell::con::from_raw(cell.value());
                                debug_assert_eq!(c.tag(), con::Int);
                                let int = cell::con::int::from_raw(c.value());
                                // int.get_tiny().unwrap() as usize
                                int.value() as usize
                            };
                            self.stack.truncate(b + 1 + noa + 7)
                        }
                        Ordering::Equal => (),
                    }
                    self.p += l;
                }
                // SwitchOn 3
                super::SwitchOnTerm => {
                    use super::swo;

                    let n = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    let a = self.deref(addr::reg(n));
                    let i = match self.store(a).tag() {
                        cell::Ref => 0,
                        cell::Con => 1,
                        cell::Lis => 2,
                        cell::Str => 3,
                    };
                    let l = (data >> (swo::SIZE * i) & ((1 << swo::SIZE) - 1))
                        as usize;
                    self.p += l;
                    self.fail = l == 0;
                }
                super::SwitchOnConstant => {
                    let n = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    let a = self.deref(addr::reg(n));
                    let c =
                        unsafe { cell::con::from_raw(self.store(a).value()) };
                    let i = data as usize;
                    match self.strgs.cons.values[i].1.get(&c) {
                        Some(l) => self.p += (*l) as usize,
                        None => self.fail = true,
                    };
                }
                super::SwitchOnStructure => {
                    let n = (data & ((1 << arity::BITS) - 1)) as usize;
                    data >>= arity::BITS;
                    let a = self.deref(addr::reg(n));
                    let i = self.store(a).value() as usize;
                    let cell = self.heap[i];
                    debug_assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    debug_assert_eq!(c.tag(), cell::con::Atom);
                    let pi = unsafe { cell::con::pi::from_raw(c.value()) };
                    let i = data as usize;
                    match self.strgs.strs.values[i].1.get(&pi) {
                        Some(l) => self.p += (*l) as usize,
                        None => self.fail = true,
                    };
                }
                // Cut 5
                super::CutBlock => {
                    debug_assert_eq!(data, 0);
                    self.b0 = self.b;
                    self.p += 1;
                }
                super::CutNeck => {
                    debug_assert_eq!(data, 0);
                    if self.b > self.b0 {
                        self.b = self.b0;
                        self.hb = {
                            let b = self.b;
                            if b == 0 {
                                0
                            } else {
                                let noa = unsafe {
                                    let cell = self.stack[b];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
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
                        match self.b.cmp(&self.e) {
                            Ordering::Less => {
                                let e = self.e;
                                let nop = unsafe {
                                    let cell = self.stack[e + 2];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
                                    // int.get_tiny().unwrap() as usize
                                    int.value() as usize
                                };
                                self.stack.truncate(e + 3 + nop)
                            }
                            Ordering::Greater => {
                                let b = self.b;
                                let noa = unsafe {
                                    let cell = self.stack[b];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
                                    // int.get_tiny().unwrap() as usize
                                    int.value() as usize
                                };
                                self.stack.truncate(b + 1 + noa + 7)
                            }
                            Ordering::Equal => (),
                        }
                        self.tidy_trail();
                    }
                    self.p += 1;
                }
                super::GetLevel => {
                    let con = |i: usize| {
                        let int = cell::con::Int::try_from(i as isize).unwrap();
                        cell::con::from_int(int)
                    };
                    debug_assert_eq!(data >> rg::BITS, 0);
                    // let v = unsafe { rg::from_raw(data as rg::Raw) };
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let cell = cell::from_con(con(self.b0));
                    match v.tag() {
                        rg::X => self.regs[n] = cell,
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            self.stack[e + 3 + n] = cell
                        }
                    }
                    self.p += 1;
                }
                super::SetLevel => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    // let v = unsafe { rg::from_raw(data as rg::Raw) };
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let cell = match v.tag() {
                        rg::X => self.regs[n],
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            self.stack[e + 3 + n]
                        }
                    };
                    assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Int);
                    let int = unsafe { cell::con::int::from_raw(c.value()) };
                    let value = int.get_tiny().unwrap();
                    assert!(value >= 0);
                    self.b0 = value as _;
                    self.p += 1;
                }
                super::CutDown => {
                    debug_assert_eq!(data >> rg::BITS, 0);
                    // let v = unsafe { rg::from_raw(data as rg::Raw) };
                    let v = unsafe {
                        let value = data & ((1 << rg::BITS) - 1);
                        rg::from_raw(value as rg::Raw)
                    };
                    let n = v.value() as usize;
                    let cell = match v.tag() {
                        rg::X => self.regs[n],
                        rg::Y => {
                            let e = self.e;
                            debug_assert!(e != 0);
                            self.stack[e + 3 + n]
                        }
                    };
                    assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Int);
                    let int = unsafe { cell::con::int::from_raw(c.value()) };
                    let value = int.get_tiny().unwrap();
                    assert!(value >= 0);
                    let b0 = value as _;
                    if self.b > b0 {
                        self.b = b0;
                        if self.b0 > self.b {
                            self.b0 = self.b;
                        }
                        self.hb = {
                            let b = self.b;
                            if b == 0 {
                                0
                            } else {
                                let noa = unsafe {
                                    let cell = self.stack[b];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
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
                        match self.b.cmp(&self.e) {
                            Ordering::Less => {
                                let e = self.e;
                                let nop = unsafe {
                                    let cell = self.stack[e + 2];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
                                    // int.get_tiny().unwrap() as usize
                                    int.value() as usize
                                };
                                self.stack.truncate(e + 3 + nop)
                            }
                            Ordering::Greater => {
                                let b = self.b;
                                let noa = unsafe {
                                    let cell = self.stack[b];
                                    debug_assert_eq!(cell.tag(), cell::Con);
                                    let c = cell::con::from_raw(cell.value());
                                    debug_assert_eq!(c.tag(), con::Int);
                                    let int =
                                        cell::con::int::from_raw(c.value());
                                    // int.get_tiny().unwrap() as usize
                                    int.value() as usize
                                };
                                self.stack.truncate(b + 1 + noa + 7)
                            }
                            Ordering::Equal => (),
                        }
                        self.tidy_trail();
                    }
                    self.p += 1;
                }
            }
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
            // if log::log_enabled!(log::Level::Debug) {
            //     self.inspect(insn);
            // }
            if self.fail {
                self.backtrack();
                if self.fail {
                    break;
                }
            }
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

    fn execute_branching(&mut self, mut pa: Pa) {
        use self::cell::con::pi;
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
}
