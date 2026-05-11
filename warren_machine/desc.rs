// rax, rcx, rdx, rbx, rsp, rbp, rsi, rdi
//  r8,  r9, r10, r11, r12, r13, r14, r15
struct State {
    fail: bool, // 1 byte
    oc: bool,   // 1 byte
    mode: Mode, // 1 byte
    noa: u8,    // 1 byte
    _padding: u32,
    p: usize,   // rbx ; a pointer in code
    cp: usize,  // r12 ; a pointer in code
    code: *mut Insn,
    regs: *mut Cell, // r9
    heap: *mut Cell, // r10
    h: usize,        // r13
    s: usize,
    hb: usize,
    stck: *mut Cell, // r11
    e: usize,        // r14
    b: usize,        // r15
    b0: usize,
    trail: *mut Cell,
    tr: usize,
}
// rbp: &Machine/&State
// wam scratch: rax rdi rsi rdx rcx r8 (r9 r10 r11)
// wam arguments: rdi rsi
// wam rvalue: rdi rsi

// sysv arguments: rdi rsi rdx rcx r8 r9
// sysv temporaries: rax rdi rsi rdx rcx r8 r9 r10 r11
// sysv 128-bit rvalue: rax rdx
// syscall arguments: rdi rsi rdx r10 r8 r9

// old: backtrack (20), deref (8), bind (6), trail (6), unwind_trail (4), tidy_trail (2), unify (3)

// new: backtrack (20), deref (8), bind (2), trail (10), unwind_trail (4), tidy_trail (2), unify (3)

// rust: occurs_check, tidy_trail, trail <- bind <- unify
// nasm: backtrack, deref, bind, trail, unwind_trail, tidy_trail

fn execute() {
    match {
        insn = code[p];
        p += 1;
        insn
    } {
        (Halt, _) => return,
        (PutVariable, data) => {
            let (r, i) = data;
            match r {
                (X, n) => {
                    let cell = Cell::Ref(Addr::Heap(h));
                    heap[h] = cell;
                    h += 1;
                    regs[n] = cell;
                    regs[i] = cell;
                }
                (Y, n) => {
                    let cell = Cell::Ref(Addr::Stack(e + 3 + n));
                    stck[e + 3..][n] = cell;
                    regs[i] = cell;
                }
            }
        }
        (PutValue, data) => {
            let (r, i) = data;
            let cell = match r {
                (X, n) => regs[n],
                (Y, n) => stck[e + 3..][n],
            };
            regs[i] = cell;
        }
        (PutUnsafeValue, data) => {
            let (r, i) = data;
            let n = match r {
                (X, _) => loop {},
                (Y, n) => n,
            };
            let (addr0, cell0) = deref(Addr::Stack(e + 3 + n));
            if addr0 >= Addr::Stack(e) && cell0.is_ref() {
                let addr1 = Addr::Heap(h);
                let cell1 = Cell::Ref(addr1);
                heap[h] = cell1;
                // if !bind(addr0, addr1) { backtrack(); }
                *cell0 = cell1;
                trail(addr0);
                regs[i] = cell1;
                h += 1;
            } else {
                regs[i] = *cell0;
            }
        }
        (PutStructure, data) => {
            let (pi, i) = data;
            let cell = Cell::Str(h + 1);
            regs[i] = cell;
            heap[h] = cell;
            h += 1;
            heap[h] = Cell::Con(Con::Atm(pi));
            h += 1;
        }
        (PutList, data) => {
            let i = data;
            regs[i] = Cell::Lis(h);
        }
        (PutConstant, data) => {
            let (c, i) = data;
            regs[i] = Cell::Con(c);
        }
        (GetVariable, data) => {
            let (r, i) = data;
            let cell = regs[i];
            let strg = match r {
                (X, n) => &regs,
                (Y, n) => {
                    if e < b && !cell.is_con() {
                        trail(Addr::Stack(e + 3 + n))
                    }
                    &stck[e + 3..]
                }
            };
            strg[n] = cell;
        }
        (GetValue, data) => {
            let (r, i) = data;
            let addr = match r {
                (X, n) => Addr::Reg(n),
                (Y, n) => Addr::Stack(e + 3 + n),
            };
            if !unify(addr, Addr::Reg(i)) {
                backtrack()
            }
        }
        (GetStructure, data) => {
            let (pi, i) = data;
            let (addr0, cell0) = deref(Addr::Reg(i));
            match *cell0 {
                (Ref, _) => {
                    let cell1 = Cell::Str(h + 1);
                    heap[h + 0] = cell1;
                    heap[h + 1] = Cell::Con(Con::Atm(pi));
                    // if !bind(addr0, Addr::Heap(h)) { backtrack(); }
                    *cell0 = cell1;
                    trail(addr0);
                    h += 2;
                    mode = Write;
                }
                (Con | Lis, _) => backtrack(),
                (Str, j) => {
                    if heap[j] == Cell::Con(pi) {
                        s = j + 1;
                        mode = Read;
                    } else {
                        backtrack();
                    }
                }
            }
        }
        (GetList, data) => {
            let i = data;
            let (addr0, cell0) = deref(Addr::Reg(i));
            match cell0 {
                (Ref, _) => {
                    let cell1 = Cell::Lis(h + 1);
                    heap[h] = cell1;
                    // if !bind(addr0, Addr::Heap(h)) { backtrack(); }
                    *cell0 = cell1;
                    trail(addr0);
                    h += 1;
                    mode = Write;
                }
                (Lis, j) => {
                    s = j;
                    mode = Read;
                }
                (Con | Str, _) => backtrack(),
            }
        }
        (GetConstant, data) => {
            let (c0, i) = data;
            let (addr, cell) = deref(Addr::Reg(i));
            match *cell {
                (Ref, _) => {
                    *cell = Cell::Con(c0);
                    trail(addr);
                }
                (Con, c1) => {
                    if c0 != c1 {
                        backtrack();
                    }
                }
                (Lis | Str, _) => backtrack(),
            }
        }
        (SetVariable, data) => {
            let r = data;
            let cell = Cell::Ref(Addr::Heap(h));
            heap[h] = cell;
            let strg = match r {
                (X, n) => &regs,
                (Y, n) => {
                    if e < b {
                        trail(Addr::Stack(e + 3 + n));
                    }
                    &stck[e + 3..]
                }
            };
            strg[n] = cell;
            h += 1;
        }
        (SetValue, data) => {
            let r = data;
            let strg = match r {
                (X, n) => &regs,
                (Y, n) => &stck[e + 3..]
            };
            let cell = strg[n];
            heap[h] = cell;
            h += 1;
        }
        (SetLocalValue, data) => {
            let r = data;
            let addr0 = match r {
                (X, n) => Addr::Reg(n),
                (Y, n) => Addr::Stack(e + 3 + n),
            };
            let (addr0, &cell0) = deref(addr0);
            if addr0 < Addr::Heap(h) || !cell0.is_ref() {
                heap[h] = *cell0;
            } else {
                let addr1 = Addr::Heap(h);
                let cell1 = Cell::Ref(addr1);
                heap[h] = cell1;
                // if !bind(addr0, addr1) { backtrack(); }
                *cell0 = cell1;
                trail(addr0);
            }
            h += 1;
        }
        (SetConstant, data) => {
            let c = data;
            heap[h] = Cell::Con(c);
            h += 1;
        }
        (SetVoid, data) => {
            let n = data;
            for i in 0..n {
                heap[h] = Cell::Ref(Addr::Heap(h));
                h += 1;
            }
        }
        (UnifyVariable, data) => {
            let r = data;
            match mode {
                Read => {
                    let cell = heap[s];
                    match r {
                        (X, n) => regs[n] = cell,
                        (Y, n) => {
                            if e < b && !cell.is_con() {
                                trail(Addr::Stack(e + 3 + n));
                            }
                            stck[e + 3..][n] = cell;
                        }
                    }
                }
                Write => {
                    let cell = Cell::Ref(Addr::Heap(h));
                    heap[h] = cell;
                    match r {
                        (X, n) => regs[n] = cell,
                        (Y, n) => {
                            if e < b {
                                trail(Addr::Stack(e + 3 + n));
                            }
                            stck[e + 3..][n] = cell;
                        }
                    }
                    h += 1;
                }
            }
            s += 1;
        }
        (UnifyValue, data) => {
            let r = data;
            match mode {
                Read => {
                    let addr = match r {
                        (X, n) => Addr::Reg(n),
                        (Y, n) => Addr::Stack(e + 3 + n),
                    };
                    if !unify(addr, Addr::Heap(s)) {
                        backtrack()
                    }
                }
                Write => {
                    let addr0 = match r {
                        (X, n) => Addr::Reg(n),
                        (Y, n) => {
                            let (addr, _) = deref(Addr::Stack(e + 3 + n));
                            addr
                        }
                        // (X, n) => {
                        //     let addr = Addr::Heap(h);
                        //     heap[h] = Cell::Ref(addr);
                        //     if !bind(Addr::Reg(n), addr) {
                        //         backtrack();
                        //     }
                        // }
                        // (Y, n) => {
                        //     let (addr0, _) = deref(Addr::Stack(e + 3 + n));
                        //     let addr1 = Addr::Heap(h);
                        //     heap[h] = Cell::Ref(addr1);
                        //     if !bind(addr1, addr0) {
                        //         backtrack();
                        //     }
                        // }
                    };
                    let addr1 = Addr::Heap(h);
                    heap[h] = Cell::Ref(addr1);
                    if !bind(addr0, addr1) {
                        backtrack();
                    }
                    h += 1;
                }
            }
            s += 1;
        }
        (UnifyLocalValue, data) => {
            let r = data;
            let addr0 = match r {
                (X, n) => Addr::Reg(n),
                (Y, n) => Addr::Stack(e + 3 + n),
            };
            match mode {
                Read => {
                    if !unify(addr0, Addr::Heap(s)) {
                        backtrack();
                    }
                }
                Write => {
                    let (addr0, _) = deref(addr0);
                    let addr1 = Addr::Heap(h);
                    heap[h] = Cell::Ref(addr1);
                    if !bind(addr0, addr1) {
                        backtrack();
                    }
                    h += 1;
                }
            }
            s += 1;
        }
        (UnifyConstant, data) => {
            let c0 = data;
            match mode {
                Read => {
                    let (addr, cell) = deref(Addr::Heap(s));
                    match *cell {
                        (Ref, _) => {
                            *cell = Cell::Con(c0);
                            trail(addr);
                        }
                        (Con, c1) => {
                            if c0 != c1 {
                                backtrack();
                            }
                        }
                        (Lis | Str, _) => backtrack(),
                    }
                }
                Write => {
                    heap[h] = Cell::Con(c);
                    h += 1;
                }
            }
            s += 1;
        }
        (UnifyVoid, data) => {
            let n = data;
            match mode {
                Read => s += n,
                Write => {
                    for _ in 0..n {
                        heap[h] = Cell::Ref(Addr::Heap(h));
                        h += 1;
                    }
                }
            }
        }
        (Allocate, data) => {
            let i;
            if e > b {
                let nop = stck[e + 2];
                i = e + 3 + nop
            }
            if e < b {
                let noa = stck[b];
                i = b + 1 + noa + 7
            }
            if b == e {
                i = 0
            }
            let nop = data;
            stck[i] = "E";
            i += 1;
            stck[i] = Cell::Con(Con::Int(e));
            e = i;
            i += 1;
            stck[i] = Cell::Con(Con::Int(cp));
            i += 1;
            stck[i] = Cell::Con(Con::Int(nop));
            i += 1;
            for _ in 0..nop {
                stck[i] = Cell::Ref(Addr::Stack(i));
                i += 1;
            }
        }
        (Deallocate, _) => {
            cp = stck[e + 1];
            e = stck[e];
        }
        (Call, data) => {
            let (nop, pa) = data;
            if e > b {
                stck[e + 2] = Cell::Con(Con::Int(nop));
            }
            cp = p;
            noa = arity(pa);
            p = next(pa);
            if fail {
                backtrack()
            }
        }
        (Exec, data) => {
            let pa = data;
            noa = arity(pa);
            p = next(pa);
            if fail {
                backtrack()
            }
        }
        (Return, _) => backtrack(),
        (Proceed, _) => p = cp,
        (TryMeElse, data) => {
            let i;
            if e > b {
                let nop = stck[e + 2];
                i = e + 3 + nop
            }
            if e < b {
                let noa = stck[b];
                i = b + 1 + noa + 7
            }
            if b == e {
                i = 0
            }
            let l = data;
            stck[i] = "B";
            i += 1;
            let _b = i;
            stck[i] = Cell::Con(Con::Int(noa));
            for j in 0..noa {
                i += 1;
                stck[i] = regs[j];
            }
            i += 1;
            stck[i] = Cell::Con(Con::Int(e)); // b + 1 + noa + 0
            i += 1;
            stck[i] = Cell::Con(Con::Int(cp)); // b + 1 + noa + 1
            i += 1;
            stck[i] = Cell::Con(Con::Int(b)); // b + 1 + noa + 2
            i += 1;
            stck[i] = Cell::Con(Con::Int(p - 1 + l)); // b + 1 + noa + 3
            i += 1;
            stck[i] = Cell::Con(Con::Int(tr)); // b + 1 + noa + 4
            i += 1;
            stck[i] = Cell::Ref(Addr::Heap(h)); // b + 1 + noa + 5
            i += 1;
            stck[i] = Cell::Con(Con::Int(b0)); // b + 1 + noa + 6
            b = _b;
            hb = h;
        }
        (RetryMeElse, data) => {
            let l = data;
            let i = b;
            noa = stck[i]; // b
            for j in 0..noa {
                i += 1;
                regs[j] = stck[i]; // b + 1 + j
            }
            i += 1;
            e = stck[i]; // b + 1 + noa + 0
            i += 1;
            cp = stck[i]; // b + 1 + noa + 1
            i += 2; // skip b
            stck[i] = Cell::Con(Con::Int(p - 1 + l)); // b + 1 + noa + 3
            i += 1;
            _tr = stck[i]; // b + 1 + noa + 4
            unwind_trail(_tr, tr);
            tr = _tr;
            i += 1;
            h = stck[i]; // b + 1 + noa + 5
            hb = h;
        }
        (TrustMe, _) => {
            let i = b;
            noa = stck[i]; // b
            for j in 0..noa {
                i += 1;
                regs[j] = stck[i]; // b + 1 + j
            }
            i += 1;
            e = stck[i]; // b + 1 + noa + 0
            i += 1;
            cp = stck[i]; // b + 1 + noa + 1
            i += 1;
            b = stck[i]; // b + 1 + noa + 2
            i += 2; // skip l'
            _tr = stck[i]; // b + 1 + noa + 4
            unwind_trail(_tr, tr);
            tr = _tr;
            i += 1;
            h = stck[i]; // b + 1 + noa + 5
            if b == 0 {
                hb = 0;
            } else {
                let _noa = stck[b];
                hb = stck[b + 1 + _noa + 5];
            }
        }
        (Try, data) => {
            let i;
            if e > b {
                let nop = stck[e + 2];
                i = e + 3 + nop
            }
            if e < b {
                let noa = stck[b];
                i = b + 1 + noa + 7
            }
            if b == e {
                i = 0
            }
            let l = data;
            stck[i] = "B";
            i += 1;
            let _b = i;
            stck[i] = noa; // b
            for j in 0..noa {
                i += 1;
                stck[i] = regs[j]; // b + 1 + j
            }
            i += 1;
            stck[i] = Cell::Con(Con::Int(e)); // b + 1 + noa + 0
            i += 1;
            stck[i] = Cell::Con(Con::Int(cp)); // b + 1 + noa + 1
            i += 1;
            stck[i] = Cell::Con(Con::Int(b)); // b + 1 + noa + 2
            i += 1;
            stck[i] = Cell::Con(Con::Int(p)); // b + 1 + noa + 3
            i += 1;
            stck[i] = Cell::Con(Con::Int(tr)); // b + 1 + noa + 4
            i += 1;
            stck[i] = Cell::Ref(Addr::Heap(h)); // b + 1 + noa + 5
            i += 1;
            stck[i] = Cell::Con(Con::Int(b0)); // b + 1 + noa + 6
            b = _b;
            hb = h;
            p += l - 1;
        }
        (Retry, data) => {
            let l = data;
            let i = b;
            noa = stck[i]; // b
            i += 1;
            for j in 0..noa {
                regs[j] = stck[i]; // b + 1 + j
                i += 1;
            }
            e = stck[i]; // b + 1 + noa + 0
            i += 1;
            cp = stck[i]; // b + 1 + noa + 1
            i += 2; // skip b
            stck[i] = Cell::Con(Con::Int(p)); // b + 1 + noa + 3
            i += 1;
            _tr = stck[i]; // b + 1 + noa + 4
            unwind_trail(_tr, tr);
            tr = _tr;
            i += 1;
            h = stck[i]; // b + 1 + noa + 5
            hb = h;
            p += l - 1;
        }
        (Trust, data) => {
            let l = data;
            let i = b;
            noa = stck[i]; // b
            i += 1;
            for j in 0..noa {
                regs[j] = stck[i]; // b + 1 + j
                i += 1;
            }
            e = stck[i]; // b + 1 + noa + 0
            i += 1;
            cp = stck[i]; // b + 1 + noa + 1
            i += 3; // skip b, p
            _tr = stck[i]; // b + 1 + noa + 4
            unwind_trail(_tr, tr);
            tr = _tr;
            i += 1;
            h = stck[i]; // b + 1 + noa + 5
            b = stck[b + 1 + noa + 2];
            if b == 0 {
                hb = 0;
            } else {
                let _noa = stck[b];
                hb = stck[b + 1 + _noa + 5];
            }
            p += l - 1;
        }
        (SwitchOnTerm, data) => {
            let (n, v, c, l, s) = data;
            let (_, &cell) = deref(Addr::Reg(n));
            let l = match cell {
                (Ref, _) => v,
                (Con, _) => c,
                (Lis, _) => l,
                (Str, _) => s,
            };
            if l == 0 {
                backtrack();
            }
            p += l - 1;
        }
        (SwitchOnConstant, data) => {
            (n, table) = data;
            // (_, &cell) = deref(Addr::Reg(n));
        }
        (SwitchOnStructure, data) => {
            (n, table) = data;
            // (_, &cell) = deref(Addr::Reg(n));
        }
        (CutBlock, _) => b0 = b,
        (CutNeck, _) => {
            if b > b0 {
                b = b0;
                if b == 0 {
                    hb = 0;
                } else {
                    let _noa = stck[b];
                    hb = stck[b + 1 + _noa + 5];
                }
                tidy_trail()
            }
        }
        (GetLevel, data) => {
            let r = data;
            let cell = Cell::Con(Con::Int(b0));
            match r {
                (X, n) => regs[n] = cell,
                (Y, n) => stck[e + 3..][n] = cell,
            }
        }
        (SetLevel, data) => {
            let r = data;
            let cell = match r {
                (X, n) => regs[n],
                (Y, n) => stck[e + 3..][n],
            };
            let (Con, c) = cell else { loop {} };
            let (Int, i) = c else { loop {} };
            if i >= 0 {
                b0 = i;
            } else {
                loop {}
            }
        }
        (CutDown, Data) => {
            let r = data;
            let cell = match r {
                (X, n) => regs[n],
                (Y, n) => stck[e + 3..][n],
            };
            let (Con, c) = cell else { loop {} };
            let (Int, i) = c else { loop {} };
            if i >= 0 {
                _b0 = i;
            } else {
                loop {}
            }
            if b > _b0 {
                b = _b0;
                if b < b0 {
                    b0 = b;
                }
                if b == 0 {
                    hb = 0;
                } else {
                    let _noa = stck[b];
                    hb = stck[b + 1 + _noa + 5];
                }
                tidy_trail()
            }
        }
    }
}
