;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Unify instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

;   Vn
_unify_variable:
    cmp byte [rbp + mode], m_read
    je .read
    cmp byte [rbp + mode], m_write
    je .write
    ud2
.read:
    mov rax, qword [rbp + S]
    mov rcx, qword [r10 + 0x8 * rax]
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    cmp rax, ir.x
    jne .ry
    ; cmp rax, ir.y
    ; jne .rx
.rx:
    mov qword [r9 + 0x8 * rdx], rcx
    add qword [rbp + S], 0x1
    next
.ry:
    add rdx, 0x3
    add rdx, r14
    cmp r14, r15
    ja .ry_out
    mov rax, rcx
    and rax, c_tmask
    cmp rax, c.con
    je .ry_out
    mov rdi, rdx
    mk_addr stack, rdi
    call _trail ; 1, rdi, rsi, 0
.ry_out:
    mov qword [r11 + 0x8 * rdx], rcx
    add qword [rbp + S], 0x1
    next
.write:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov rcx, rdx
    mov rdx, r13
    mk_ca heap, rdx
    mov qword [r10 + 0x8 * r13], rdx
    cmp rax, ir.x
    jne .wy
    ; cmp rax, ir.y
    ; jne .wx
.wx:
    mov qword [r9 + 0x8 * rcx], rdx
    add r13, 0x1
    add qword [rbp + S], 0x1
    next
.wy:
    add rcx, 0x3
    add rcx, r14
    cmp r14, r15
    ja .wy_out
    ; mov rax, rcx
    ; and rax, c_tmask
    ; cmp rax, c.con
    ; je .wy_out
    mov rdi, rdx
    mk_addr stack, rdi
    call _trail ; 1, rdi, rsi, 0
.wy_out:
    mov qword [r11 + 0x8 * rcx], rdx
    add r13, 0x1
    add qword [rbp + S], 0x1
    next
.size: dq $ - _unify_variable

;   Vn
_unify_value:
    cmp byte [rbp + mode], m_read
    je .read
    cmp byte [rbp + mode], m_write
    je .write
    ud2
.read:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov r8, rax
    mov rax, rdx
    mk_addr reg, rax
    cmp r8, ir.x
    je .rz
    add rdx, 0x3
    add rdx, r14
    mov rax, rdx
    mk_addr stack, rax
    ; cmp r8, ir.y
    ; je .rz
.rz:
    mov rcx, qword [rbp + S]
    mk_addr heap, rcx
    prologue
    mov rdx, rcx ; Addr
    mov rsi, rax ; Addr
    mov rdi, rbp ; &mut Machine
    call _unify
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    add qword [rbp + S], 0x1
    next
.write:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov r8, rax
    mov rdi, rdx
    mk_addr reg, rdi
    cmp r8, ir.x
    je .wz
    add rdx, 0x3
    add rdx, r14
    mov rdi, rdx
    mk_addr stack, rdi
    call _deref ; 1, rdi, rsi, r8, 2
    ; cmp r8, ir.y
    ; je .wz
.wz:
    mov rcx, r13
    mk_addr heap, rcx
    mov rdx, rcx
    mk_cell ref, rdx
    mov qword [r10 + 0x8 * r13], rdx
    prologue
    mov rdx, rcx ; Addr
    mov rsi, rdi ; Addr
    mov rdi, rbp ; &mut Machine
    call _bind
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    add r13, 0x1
    add qword [rbp + S], 0x1
    next
.size: dq $ - _unify_value

;   Vn
_unify_local_value:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov r8, rax
    mov rdi, rdx
    mk_addr reg, rdi
    cmp r8, ir.x
    je .z
    add rdx, 0x3
    add rdx, r14
    mov rdi, rdx
    mk_addr stack, rdi
    ; cmp r8, ir.y
    ; je .z
.z:
    cmp byte [rbp + mode], m_read
    je .read
    cmp byte [rbp + mode], m_write
    je .write
    ud2
.read:
    mov rcx, qword [rbp + S]
    mk_addr heap, rcx
    prologue
    mov rdx, rcx ; Addr
    mov rsi, rdi ; Addr
    mov rdi, rbp ; &mut Machine
    call _unify
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    add qword [rbp + S], 0x1
    next
.write:
    call _deref ; 1, rdi, rsi, r8, 2
    mov rcx, r13
    mk_addr heap, rcx
    mov rdx, rcx
    mk_cell ref, rdx
    mov qword [r10 + 0x8 * r13], rdx
    prologue
    mov rdx, rcx ; Addr
    mov rsi, rdi ; Addr
    mov rdi, rbp ; &mut Machine
    call _bind
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    add r13, 0x1
    add qword [rbp + S], 0x1
    next
.size: dq $ - _unify_local_value

;   Con
_unify_constant:
    cmp byte [rbp + mode], m_read
    je .read
    cmp byte [rbp + mode], m_write
    je .write
    ud2
.read:
    mov rdi, qword [rbp + S]
    mk_addr heap, rdi
    call _deref ; 1, rdi, rsi, r8, 2
    mov rcx, qword [rsi]
    mov r8, rcx
    and r8, c_tmask
    cmp r8, c.ref
    je .ref
    cmp r8, c.con
    je .con
    add qword [rbp + S], 0x1
    jmp _backtrack
.ref:
    mk_cell con, rdx
    mov qword [rsi], rdx
    call _trail ; 1, rdi, rsi, 0
    add qword [rbp + S], 0x1
    next
.con:
    shr rcx, c_tbits+c_fbits
    add qword [rbp + S], 0x1
    cmp rdx, rcx
    jne _backtrack
    next
.write:
    mk_cell con, rdx
    mov qword [r10 + 0x8 * r13], rdx
    add r13, 0x1
    add qword [rbp + S], 0x1
    next
.size: dq $ - _unify_constant

;   N
_unify_void:
    cmp byte [rbp + mode], m_read
    je .read
    cmp byte [rbp + mode], m_write
    je .write
    ud2
.read:
    add qword [rbp + S], rdx
    next
.write:
    mov rcx, rdx
    jmp .test
.loop:
    mov rax, r13
    mk_ca heap, rax
    mov qword [r10 + 0x8 * r13], rax
    add r13, 0x1
    sub rcx, 0x1
.test:
    cmp rcx, 0x0
    jnz .loop
    next
.size: dq $ - _unify_void
