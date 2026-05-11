;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Set instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

;   Vn
_set_variable:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov rcx, r13
    mk_ca heap, rcx
    mov qword [r10 + 0x8 * r13], rcx
    mov r8, r9
    cmp rax, ir.x
    je .z
    add rdx, 0x3
    add rdx, r14
    mov r8, r11
    cmp r14, r15
    ja .z
    ; mov rax, rcx
    ; and rax, c_tmask
    ; cmp rax, c.con
    ; je .z
    ;mov rdi, rdx
    ;mk_addr stack, rdi
    ;call _trail ; 1, rdi, rsi, r8, 0
    mov rax, rdx
    mk_ca stack, rax
    mov rdi, qword [rbp + trail]
    mov rsi, qword [rbp + TR]
    mov qword [rdi + 0x8 * rsi], rax
    add rsi, 0x1
    mov qword [rbp + TR], rsi
.z:
    mov qword [r8 + 0x8 * rdx], rcx
    add r13, 0x1
    next
.size: dq $ - _set_variable

;   Vn
_set_value:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov r8, r9
    cmp rax, ir.x
    je .z
    mov r8, r11
    add rdx, 0x3
    add rdx, r14
.z:
    mov rcx, qword [r8 + 0x8 * rdx]
    mov qword [r10 + 0x8 * r13], rcx
    add r13, 0x1
    next
.size: dq $ - _set_value

;   Vn
_set_local_value:
    mov r8, rdx
    and r8, ir_tmask
    shr rdx, ir_tbits
    mov rdi, rdx
    mk_addr reg, rdi
    cmp r8, ir.x
    je .z
    mov rdi, rdx
    add rdi, 0x3
    add rdi, r14
    mk_addr stack, rdi
    ; cmp r8, ir.y
    ; je .z
.z:
    call _deref ; 1, rdi, rsi, r8, 2
    mov rdx, r13
    mk_addr heap, rdx
    ror rdi, ca_tbits
    ror rdx, ca_tbits
    cmp rdi, rdx
    jb .fast
    rol rdi, ca_tbits
    rol rdx, ca_tbits
    mov r8, qword [rsi]
    and r8, c_tmask
    cmp r8, c.ref
    je .slow
    ; jmp .fast
.fast:
    mov rdx, qword [rsi]
    mov qword [r10 + 0x8 * r13], rdx
    add r13, 0x1
    next
.slow:
    mk_cell ref, rdx
    mov qword [r10 + 0x8 * r13], rdx
    mov qword [rsi], rdx
    ;call _trail ; 1, rdi, rsi, r8, 0
    cmp r14, r15
    ja .skip
.trail:
    mov rax, rdi
    mk_cell ref, rax
    mov rdi, qword [rbp + trail]
    mov rsi, qword [rbp + TR]
    mov qword [rdi + 0x8 * rsi], rax
    add rsi, 0x1
    mov qword [rbp + TR], rsi
.skip:
    add r13, 0x1
    next
.size: dq $ - _set_local_value

;   Con
_set_constant:
    mk_cell con, rdx
    mov qword [r10 + 0x8 * r13], rdx
    add r13, 0x1
    next
.size: dq $ - _set_constant

;   N
_set_void:
    mov rcx, rdx
    jmp .test
.loop:
    mov rdx, r13
    mk_ca heap, rdx
    mov qword [r10 + 0x8 * r13], rdx
    add r13, 0x1
    sub rcx, 0x1
.test:
    cmp rcx, 0x0
    jne .loop
    next
.size: dq $ - _set_void
