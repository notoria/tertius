;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Get instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

;   Vn, Xi
_get_variable:
    mov rcx, rdx
    and rcx, ar_mask
    shr rdx, ar_bits
    mov rcx, qword [r9 + 0x8 * rcx]
    mov rax, rdx
    shr rdx, ir_tbits
    and rax, ir_tmask
    mov r8, r9
    cmp rax, ir.x
    je .z
    add rdx, 0x3
    add rdx, r14
    mov r8, r11
    cmp r14, r15
    ja .z
    mov rax, rcx
    and rax, c_tmask
    cmp rax, c.con
    je .z
    mov rax, rdx
    ; mk_addr stack, rax
    ; call _trail ; 1, rdi, rsi, r8, 0
    mk_ca stack, rax
    mov rdi, qword [rbp + trail]
    mov rsi, qword [rbp + TR]
    mov qword [rdi + 0x8 * rsi], rax
    add rsi, 0x1
    mov qword [rbp + TR], rsi
.z:
    mov qword [r8 + 0x8 * rdx], rcx
    next
.size: dq $ - _get_variable

;   Vn, Xi
_get_value:
    mov rcx, rdx
    and rdx, ar_mask
    shr rcx, ar_bits
    mov rax, rcx
    shr rcx, ir_tbits
    and rax, ir_tmask
    mov rsi, rcx
    mk_addr reg, rsi
    cmp rax, ir.x
    je .z
    add rcx, 0x3
    add rcx, r14
    mov rsi, rcx
    mk_addr stack, rsi
    ; cmp rax, ir.y
    ; je .z
.z:
    mk_addr reg, rdx
    prologue
    ; mov rdx, rdx ; Addr
    ; mov rsi, rsi ; Addr
    mov rdi, rbp ; &mut Machine
    call _unify
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.size: dq $ - _get_value

;   Pi, Xi
_get_structure:
    mov rdi, rdx
    and rdi, ar_mask
    shr rdx, ar_bits
    mk_addr reg, rdi
    call _deref ; 1, rdi, rsi, r8, 2
    mov rax, qword [rsi]
    mov r8, rax
    and r8, c_tmask
    cmp r8, c.ref
    je .ref
    cmp r8, c.str
    je .str
    jmp _backtrack
.ref:
    mov rax, r13
    add rax, 0x1
    mk_cell str, rax
    mov qword [rsi], rax
    mov qword [r10 + 0x8 * (r13 + 0x0)], rax
    mk_cc atm, rdx
    mov qword [r10 + 0x8 * (r13 + 0x1)], rdx
    call _trail ; 1, rdi, rsi, r8, 0
    add r13, 0x2
    mov byte [rbp + mode], m_write
    next
.str:
    shr rax, c_tbits+c_fbits
    mov rcx, qword [r10 + 0x8 * rax]
    shr rcx, c_tbits+c_fbits+cc_tbits
    cmp rcx, rdx
    jne _backtrack
    add rax, 0x1
    mov qword [rbp + S], rax
    mov byte [rbp + mode], m_read
    next
.size: dq $ - _get_structure

;   Xi
_get_list:
    ; and rdx, ar_mask
    mk_addr reg, rdx
    mov rdi, rdx
    call _deref ; 1, rdi, rsi, r8, 2
    mov rdx, qword [rsi]
    mov r8, rdx
    and r8, c_tmask
    cmp r8, c.ref
    je .ref
    cmp r8, c.lis
    je .lis
    jmp _backtrack
.ref:
    mov rdx, r13
    add rdx, 0x1
    mk_cell lis, rdx
    mov qword [r10 + 0x8 * r13], rdx
    mov qword [rsi], rdx
    call _trail ; 1, rdi, rsi, r8, 0
    add r13, 0x1
    mov byte [rbp + mode], m_write
    next
.lis:
    shr rdx, c_tbits+c_fbits
    mov qword [rbp + S], rdx
    mov byte [rbp + mode], m_read
    next
.size: dq $ - _get_list

;   Con, Xi
_get_constant:
    mov rdi, rdx
    and rdi, ar_mask
    shr rdx, ar_bits
    mk_addr reg, rdi
    call _deref ; 1, rdi, rsi, r8, 2
    mov rax, qword [rsi]
    mov r8, rax
    and r8, c_tmask
    cmp r8, c.ref
    je .ref
    cmp r8, c.con
    je .con
    jmp _backtrack
.ref:
    mk_cell con, rdx
    mov qword [rsi], rdx
    call _trail ; 1, rdi, rsi, r8, 0
    next
.con:
    shr rax, c_tbits+c_fbits
    cmp rdx, rax
    jne _backtrack
    next
.size: dq $ - _get_constant
