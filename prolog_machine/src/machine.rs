use alloc::string::String;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::mem;
use core::num::Wrapping;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use core::sync::atomic::AtomicBool;

use hashbrown::HashMap;
use prolog::ops::Ops;
use stream::Stream;

use crate::insn::Insn;
use crate::storage::Storages;
use crate::{Addr, Cell, Flags, Mode, Pa, Pi};
use crate::{addr, arity, cell, gcollector as gc, insn};

// #[derive(Clone)]
#[repr(C)]
pub struct Machine {
    pub fail: bool,
    #[cfg(feature = "native")]
    _padding0: u8,
    pub mode: Mode,
    pub(crate) noa: u8,
    #[cfg(feature = "native")]
    _padding1: u32,
    #[cfg(feature = "native")]
    pub(crate) cptr: *mut Insn,
    pub(crate) p: usize,
    pub(crate) cp: usize,
    #[cfg(feature = "native")]
    pub(crate) rptr: *mut Cell,
    #[cfg(feature = "native")]
    pub(crate) hptr: *mut Cell,
    pub(crate) h: usize,
    pub(crate) s: usize,
    pub(crate) hb: usize,
    #[cfg(feature = "native")]
    pub(crate) sptr: *mut Cell,
    pub(crate) e: usize,
    pub(crate) b: usize,
    pub(crate) b0: usize,
    #[cfg(feature = "native")]
    pub(crate) tptr: *mut Cell,
    pub(crate) tr: usize,

    // Miscellaneous
    pub inferences: Wrapping<u64>,
    pub flags: Flags,
    pub ops: Ops,
    pub environment: Environment,
    pub(crate) pi_pa: HashMap<Pi, Pa>,

    // Storage
    pub(crate) code: Vec<Insn>,
    pub(crate) regs: Vec<Cell>,
    pub(crate) heap: Vec<Cell>,
    pub(crate) stack: Vec<Cell>,
    pub(crate) trail: Vec<Cell>,

    // Stream
    pub streams: HashMap<usize, Stream>,
    pub alias_stream: HashMap<prolog::Atom, usize>,

    // Exception
    pub(crate) block: usize,
    pub(crate) ball: Vec<Cell>,

    // iStorage
    pub(crate) istorage: HashMap<isize, Vec<(Cell, Vec<Cell>)>>,

    // Garbage Collector
    pub(crate) infos: gc::Infos,
    pub(crate) strgs: Storages,

    // Extra
    #[cfg(feature = "memory")]
    pub oom: fn() -> bool,
    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    pub interrupt: Arc<AtomicBool>,
}

impl Machine {
    pub fn empty() -> Machine {
        Machine {
            fail: false,
            #[cfg(feature = "native")]
            _padding0: 0,
            mode: Mode::Write,
            noa: 0,
            #[cfg(feature = "native")]
            _padding1: 0,

            #[cfg(feature = "native")]
            cptr: core::ptr::null_mut(),
            p: !0,
            cp: !0,
            #[cfg(feature = "native")]
            rptr: core::ptr::null_mut(),
            #[cfg(feature = "native")]
            hptr: core::ptr::null_mut(),
            h: 0,
            s: 0,
            hb: 0,
            b0: 0,
            #[cfg(feature = "native")]
            sptr: core::ptr::null_mut(),
            e: 0,
            b: 0,
            #[cfg(feature = "native")]
            tptr: core::ptr::null_mut(),
            tr: 0,

            inferences: Wrapping(0),
            flags: Flags::default(),
            ops: Ops::default(),
            environment: Environment::new(),
            pi_pa: HashMap::new(),

            code: Vec::new(),
            regs: Vec::new(),
            heap: Vec::new(),
            stack: Vec::new(),
            trail: Vec::new(),

            streams: HashMap::new(),
            alias_stream: HashMap::new(),

            block: 0,
            ball: Vec::new(),

            istorage: HashMap::new(),

            infos: gc::Infos::default(),
            strgs: Storages::new(),

            #[cfg(feature = "memory")]
            oom: || false,
            #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
            interrupt: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn options() -> MachineOptions {
        MachineOptions::new()
    }

    // /// Clear global registers.
    // pub fn clear_gregs(&mut self) {
    //     self.p = usize::MAX
    // }

    pub fn clear_trail(&mut self) {
        self.tr = 0;
        self.trail.clear()
    }

    /// Clear variables.
    pub fn clear_regs(&mut self) {
        let f = |(i, cell)| {
            let _: &mut _ = cell;
            *cell = cell::from_ref(addr::reg(i));
        };
        self.regs.iter_mut().enumerate().for_each(f)
    }

    pub fn clear_heap(&mut self) {
        self.h = 0;
        self.s = 0;
        self.hb = 0;
        self.heap.clear()
    }

    pub fn clear_stack(&mut self) {
        self.e = 0;
        self.b = 0;
        self.b0 = 0;
        self.stack.clear()
    }

    pub fn clear_error(&mut self) {
        self.block = 0;
        self.ball.clear()
    }

    pub fn is_unbound(&self, a: Addr) -> bool {
        let cell = self.store(a);
        match cell.tag() {
            cell::Ref => cell.value() == a.into_raw(),
            _ => false,
        }
    }

    // #[cold]
    // fn occurs_check(&mut self, a0: Addr, a1: Addr) {
    //     use core::ops::ControlFlow;

    //     self.fail = self
    //         .post_order_path(a1, |side| {
    //             use either::Either;

    //             match side {
    //                 Either::Left(a) if a == a0 => ControlFlow::Break(()),
    //                 _ => ControlFlow::Continue(()),
    //             }
    //         })
    //         .is_break()
    // }

    #[cfg(feature = "native")]
    #[unsafe(no_mangle)]
    pub extern "sysv64" fn _bind(&mut self, a0: Addr, a1: Addr) {
        self.epilogue();
        self.bind(a0, a1);
        self.prologue();
    }

    pub fn bind(&mut self, mut a0: Addr, mut a1: Addr) {
        let mut cell0 = *self.store(a0);
        let mut cell1 = *self.store(a1);
        if !(cell0.tag() == cell::Ref && (cell1.tag() != cell::Ref || a1 < a0))
        {
            mem::swap(&mut a0, &mut a1);
            mem::swap(&mut cell0, &mut cell1);
        }
        debug_assert!(
            cell0.tag() == cell::Ref && (cell1.tag() != cell::Ref || a1 < a0)
        );
        debug_assert!(self.is_unbound(a0));
        if self.flags.occurs_check {
            if !(a0.tag() == addr::Stack || cell1.tag() == cell::Con) {
                use core::ops::ControlFlow;

                if self
                    .post_order_path(a1, |side| {
                        use either::Either;

                        match side {
                            Either::Left(a) if a == a0 => {
                                ControlFlow::Break(())
                            }
                            _ => ControlFlow::Continue(()),
                        }
                    })
                    .is_break()
                {
                    self.fail = true;
                    return;
                }
            }
        }
        // if self.flags.occurs_check {
        //     if !(a0.tag() == addr::Stack || cell1.tag() == cell::Con) {
        //         self.occurs_check(a0, a1);
        //         if self.fail {
        //             return;
        //         }
        //     }
        // }
        // match a0.into() {
        //     (addr::Reg, i) => self.regs[i] = cell1,
        //     (addr::Heap, i) => self.heap[i] = cell1,
        //     (addr::Stack, i) => self.stack[i] = cell1,
        // }
        unsafe {
            match a0.into() {
                (addr::Reg, i) => *self.regs.as_mut_ptr().add(i) = cell1,
                (addr::Heap, i) => *self.heap.as_mut_ptr().add(i) = cell1,
                (addr::Stack, i) => *self.stack.as_mut_ptr().add(i) = cell1,
            }
        }
        self.trail(a0);
    }

    pub fn store(&self, a: Addr) -> &Cell {
        // #[cfg(target_arch = "x86_64")]
        // unsafe {
        //     use core::arch::x86_64::{_MM_HINT_NTA, _mm_prefetch};
        //     match a.into() {
        //         (addr::Reg, i) => {
        //             let ptr = self.regs.as_ptr().add(i) as *const _;
        //             _mm_prefetch(ptr, _MM_HINT_NTA);
        //         }
        //         (addr::Heap, i) => {
        //             let ptr = self.heap.as_ptr().add(i) as *const _;
        //             _mm_prefetch(ptr, _MM_HINT_NTA);
        //         }
        //         (addr::Stack, i) => {
        //             let ptr = self.stack.as_ptr().add(i) as *const _;
        //             _mm_prefetch(ptr, _MM_HINT_NTA);
        //         }
        //     }
        // }
        // match a.into() {
        //     (addr::Reg, i) => &self.regs[i],
        //     (addr::Heap, i) => &self.heap[i],
        //     (addr::Stack, i) => &self.stack[i],
        // }
        unsafe {
            match a.into() {
                (addr::Reg, i) => &*self.regs.as_ptr().add(i),
                (addr::Heap, i) => &*self.heap.as_ptr().add(i),
                (addr::Stack, i) => &*self.stack.as_ptr().add(i),
            }
        }
    }

    pub fn store_mut(&mut self, a: Addr) -> &mut Cell {
        // match a.into() {
        //     (addr::Reg, i) => &mut self.regs[i],
        //     (addr::Heap, i) => &mut self.heap[i],
        //     (addr::Stack, i) => &mut self.stack[i],
        // }
        unsafe {
            match a.into() {
                (addr::Reg, i) => &mut *self.regs.as_mut_ptr().add(i),
                (addr::Heap, i) => &mut *self.heap.as_mut_ptr().add(i),
                (addr::Stack, i) => &mut *self.stack.as_mut_ptr().add(i),
            }
        }
    }

    pub fn deref(&self, mut a0: Addr) -> Addr {
        loop {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref if cell.value() != a0.into_raw() => {
                    a0 = unsafe { addr::from_raw(cell.value()) }
                }
                _ => break a0,
            }
        }
    }

    #[cfg(feature = "native")]
    #[unsafe(no_mangle)]
    pub extern "sysv64" fn _unify(&mut self, a0: Addr, a1: Addr) {
        self.epilogue();
        self.unify(a0, a1);
        self.prologue();
    }

    pub fn unify(&mut self, mut a0: Addr, mut a1: Addr) {
        use hashbrown::HashSet;

        use self::cell::con;

        // let occurs_check = |mchn: &mut Machine, a0, a1| {
        //     use core::ops::ControlFlow;

        //     debug_assert_eq!(mchn.store(a0).tag(), cell::Ref);
        //     mchn.pre_order_walk(a1, |cell| {
        //         if cell.tag() == cell::Ref && cell.value() == a0.into_raw() {
        //             ControlFlow::Break(())
        //         } else {
        //             ControlFlow::Continue(())
        //         }
        //     })
        //     .is_break()
        // };
        self.fail = false;
        let mut visited = HashSet::new();
        let mut pdl = Vec::new();
        loop {
            'unify: {
                let (a0, a1) = (self.deref(a0), self.deref(a1));
                if a0 == a1 {
                    break 'unify;
                }
                let (cell0, cell1) = (*self.store(a0), *self.store(a1));
                if cell0 == cell1 {
                    break 'unify;
                }
                match (cell0.tag(), cell1.tag()) {
                    // (cell::Ref, cell::Ref) => self.bind(a0, a1),
                    // (cell::Ref, _) => {
                    //     if !(a0.tag() == addr::Stack
                    //         || cell1.tag() == cell::Con)
                    //     {
                    //         self.fail = occurs_check(self, a0, a1)
                    //     }
                    //     if self.fail {
                    //         break 'unify;
                    //     }
                    //     self.bind(a0, a1)
                    // }
                    // (_, cell::Ref) => {
                    //     if !(a1.tag() == addr::Stack
                    //         || cell0.tag() == cell::Con)
                    //     {
                    //         self.fail = occurs_check(self, a1, a0)
                    //     }
                    //     if self.fail {
                    //         break 'unify;
                    //     }
                    //     self.bind(a1, a0)
                    // }
                    (cell::Ref, _) | (_, cell::Ref) => self.bind(a0, a1),
                    (cell::Con, cell::Con) => self.fail = true,
                    (cell::Lis, cell::Lis) => {
                        let i0 = cell0.value() as usize;
                        let i1 = cell1.value() as usize;
                        let (a2, a3) =
                            if a0 < a1 { (a0, a1) } else { (a1, a0) };
                        if !visited.insert((a2, a3)) {
                            break 'unify;
                        }
                        let arity = 2;
                        pdl.extend(
                            (0..arity).map(|i| {
                                (addr::heap(i0 + i), addr::heap(i1 + i))
                            }),
                        );
                    }
                    (cell::Str, cell::Str) => {
                        let i0 = cell0.value() as usize;
                        let i1 = cell1.value() as usize;
                        let cell0 = self.heap[i0];
                        let cell1 = self.heap[i1];
                        debug_assert_eq!(
                            (cell0.tag(), cell1.tag()),
                            (cell::Con, cell::Con)
                        );
                        debug_assert_eq!(
                            {
                                let (c0, c1) = unsafe {
                                    (
                                        con::from_raw(cell0.value()),
                                        con::from_raw(cell1.value()),
                                    )
                                };
                                (c0.tag(), c1.tag())
                            },
                            (con::Atom, con::Atom)
                        );
                        // let pi0 = unsafe {
                        //     let c = con::from_raw(cell0.value());
                        //     con::pi::from_raw(c.value())
                        // };
                        // let pi1 = unsafe {
                        //     let c = con::from_raw(cell0.value());
                        //     con::pi::from_raw(c.value())
                        // };
                        if cell0 != cell1 {
                            self.fail = true;
                            break 'unify;
                        }
                        let (a2, a3) =
                            if a0 < a1 { (a0, a1) } else { (a1, a0) };
                        if !visited.insert((a2, a3)) {
                            break 'unify;
                        }
                        let arity = unsafe {
                            let c = con::from_raw(cell0.value());
                            let pi = con::pi::from_raw(c.value());
                            *pi.arity() as usize
                        };
                        pdl.extend(
                            (1..arity + 1).map(|i| {
                                (addr::heap(i0 + i), addr::heap(i1 + i))
                            }),
                        )
                    }
                    _ => self.fail = true,
                }
            }
            if self.fail {
                break;
            }
            (a0, a1) = match pdl.pop() {
                Some((a0, a1)) => (a0, a1),
                None => break,
            }
        }
    }

    pub fn predicate_address(&self, pi: &Pi) -> Option<Pa> {
        use crate::insn::pa;
        use crate::system::Function::Call;

        let (name, arity) = (pi.name(), pi.arity());
        let name = &*crate::debug::P(self, &name);
        match (name, *arity) {
            // ("call", a) if a > 0 => Some(Pa::from((Call, arity))),
            ("call", a) if a > 0 => Some(pa::function(arity, Call)),
            _ => self.pi_pa.get(pi).copied(),
        }
    }

    pub fn address_predicate(&self, pa0: &Pa) -> Option<Pi> {
        use crate::insn::pa;

        match pa0.tag() {
            pa::Runtime => unsafe {
                Some(cell::con::pi::from_raw(pa0.value() as cell::Raw))
            },
            _ => {
                self.pi_pa.iter().find(|&(_, pa)| pa0 == pa).map(|(pi, _)| *pi)
            }
        }
    }

    pub fn code_pi(&self, p0: usize) -> Option<Pi> {
        use crate::insn::{chc, ctl, pa};

        if p0 >= self.code.len() {
            return None;
        }
        match self
            .pi_pa
            .iter()
            .filter_map(|(&pi, &pa)| match pa.tag() {
                pa::Compiled => {
                    let p = (pa.value() >> arity::BITS) as usize;
                    Some((pi, p))
                }
                _ => None,
            })
            .filter(|&(_, p)| p <= p0)
            .max_by_key(|&(_, p)| p)
        {
            Some((pi, mut p)) => {
                let p1 = p;
                let mut exit = 0;
                for insn in self.code[p1..].iter() {
                    match (insn.tag(), insn.value()) {
                        (insn::Ctl, insn) if exit == 0 => {
                            let insn = unsafe { ctl::from_raw(insn) };
                            match insn.tag() {
                                ctl::Execute | ctl::Return | ctl::Proceed => {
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
                    p += 1;
                    if p >= p0 {
                        return Some(pi);
                    }
                }
                None
            }
            None => None,
            // None => {
            //     use insn::ctl;

            //     let insn = self.code[p0];
            //     let insn::Ctl = insn.tag() else { return None };
            //     let insn = unsafe { ctl::from_raw(insn.value()) };
            //     let (tag, value) = (insn.tag(), insn.value());
            //     let (ctl::Call | ctl::Execute) = tag else { return None };
            //     let pa = unsafe { pa::from_raw(value & ((1 << pa::BITS) - 1)) };
            //     self.address_predicate(&pa)
            // }
        }
    }

    pub fn trail(&mut self, a: Addr) {
        let hb = addr::heap(self.hb);
        let h = addr::heap(self.h);
        let b = addr::stack(self.b);
        if a < hb || (h < a && a < b) {
            self.trail.push(cell::from_ref(a));
            self.tr += 1;
        }
    }

    pub fn unwind_trail(&mut self, tr0: usize, tr1: usize) {
        self.trail[tr0..tr1]
            .iter()
            .copied()
            .map(|cell| {
                debug_assert_eq!(cell.tag(), cell::Ref);
                unsafe { addr::from_raw(cell.value()) }
            })
            .for_each(|a| match a.into() {
                (addr::Reg, i) => self.regs[i] = cell::from_ref(a),
                (addr::Heap, i) => self.heap[i] = cell::from_ref(a),
                (addr::Stack, i) => self.stack[i] = cell::from_ref(a),
            })
    }

    // #[unsafe(no_mangle)]
    pub fn tidy_trail(&mut self) {
        // #[cfg(feature = "native")]
        // self.epilogue();
        if self.b == 0 {
            self.tr = 0;
            self.trail.clear();
            return;
        }
        let hb = addr::heap(self.hb);
        let h = addr::heap(self.h);
        let b = addr::stack(self.b);
        let mut i = {
            let b = self.b;
            let noa = unsafe {
                let cell = self.stack[b];
                let c = cell::con::from_raw(cell.value());
                let int = cell::con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            };
            unsafe {
                let cell = self.stack[b + 1 + noa + 4];
                let c = cell::con::from_raw(cell.value());
                let int = cell::con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            }
        };
        assert!(self.tr == self.trail.len());
        // self.trail
        //     .extract_if(i..tr, |a| !(a < hb || (h < a && a < b)))
        //     .for_each(mem::drop);
        while i < self.tr {
            let cell = self.trail[i];
            debug_assert_eq!(cell.tag(), cell::Ref);
            let a = unsafe { addr::from_raw(cell.value()) };
            if a < hb || (h < a && a < b) {
                i += 1;
            } else {
                self.trail.swap_remove(i);
                self.tr -= 1;
            }
        }
        // #[cfg(feature = "native")]
        // self.prologue();
    }

    pub fn backtrack(&mut self) {
        let b = self.b;
        if b == 0 {
            self.fail = true;
        } else {
            self.fail = false;
            let noa = unsafe {
                let cell = self.stack[b];
                let c = cell::con::from_raw(cell.value());
                let int = cell::con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            };
            self.b0 = unsafe {
                let cell = self.stack[b + 1 + noa + 6];
                let c = cell::con::from_raw(cell.value());
                let int = cell::con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            };
            self.p = unsafe {
                let cell = self.stack[b + 1 + noa + 3];
                let c = cell::con::from_raw(cell.value());
                let int = cell::con::int::from_raw(c.value());
                // int.get_tiny().unwrap() as usize
                int.value() as usize
            };
        }
    }
}

#[derive(Debug, Clone)]
pub struct Environment {
    pub arguments: Vec<String>,
    pub library: Option<String>,
}

impl Environment {
    pub fn new() -> Self {
        let arguments = Vec::new();
        let library = None;
        Self { arguments, library }
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct MachineOptions {
    streams: HashMap<usize, Stream>,
    alias_stream: HashMap<prolog::Atom, usize>,
    sysmap: bool,
    environment: Environment,
}

impl MachineOptions {
    pub fn new() -> MachineOptions {
        MachineOptions {
            streams: HashMap::new(),
            alias_stream: HashMap::new(),
            sysmap: false,
            environment: Environment::new(),
        }
    }

    pub fn stream_alias<T>(mut self, stream: Stream, alias: T) -> Self
    where
        T: Into<prolog::Atom>,
    {
        let id = self.streams.len();
        self.streams.insert(id, stream);
        self.alias_stream.insert(alias.into(), id);
        self
    }

    pub fn sysfunc(mut self, enable: bool) -> Self {
        self.sysmap = enable;
        self
    }

    pub fn environment(mut self, env: Environment) -> Self {
        self.environment = env;
        self
    }

    pub fn build(self) -> Machine {
        let mut mchn = Machine::empty();
        let arity = crate::arity::MAX as usize + 1;
        mchn.regs.reserve(arity);
        let min = mchn.infos.heap.min;
        mchn.heap.reserve(min);
        mchn.stack.reserve(min);
        mchn.trail.reserve(min);
        (0..arity).for_each(|i| {
            mchn.regs.push(cell::from_ref(addr::reg(i)));
        });
        mchn.streams = self.streams;
        mchn.alias_stream = self.alias_stream;
        if self.sysmap {
            mchn.pi_pa = mchn.map();
        }
        mchn.environment = self.environment;
        mchn
    }
}

impl Default for MachineOptions {
    fn default() -> Self {
        Self::new()
    }
}
