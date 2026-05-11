;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Put instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

;   Vn, Xi
_put_variable:
    mov rcx, rdx
    and rcx, ar_mask
    shr rdx, ar_bits
    mov rax, rdx
    shr rdx, ir_tbits
    and rax, ir_tmask
    cmp rax, ir.x
    jne .y
    ; cmp rax, ir.y
    ; jne .x
.x:
    mov rax, r13
    mk_ca heap, rax
    mov qword [r10 + 0x8 * r13], rax
    add r13, 0x1
    mov qword [r9 + 0x8 * rdx], rax
    mov qword [r9 + 0x8 * rcx], rax
    next
.y:
    add rdx, 0x3
    add rdx, r14
    mov rax, rdx
    mk_ca stack, rax
    mov qword [r11 + 0x8 * rdx], rax
    mov qword [r9 + 0x8 * rcx], rax
    next
.size: dq $ - _put_variable

;   Vn, Xi
_put_value:
    mov rcx, rdx
    and rcx, ar_mask
    shr rdx, ar_bits
    mov rax, rdx
    shr rdx, ir_tbits
    and rax, ir_tmask
    mov r8, r9
    cmp rax, ir.x
    je .z
    add rdx, 0x3
    add rdx, r14
    mov r8, r11
    ; cmp rax, ir.y
    ; je .z
.z:
    mov rax, qword [r8 + 0x8 * rdx]
    mov qword [r9 + 0x8 * rcx], rax
    next
.size: dq $ - _put_value

;   Yn, Xi
_put_unsafe_value:
    mov rdi, rdx
    and rdx, ar_mask
    shr rdi, ir_tbits+ar_bits
    add rdi, 0x3
    add rdi, r14
    mk_addr stack, rdi
    call _deref ; 1, rdi, rsi, r8, 2
    mov r8, r14
    mk_addr stack, r8
    ror rdi, ca_tbits
    ror r8, ca_tbits
    cmp rdi, r8
    jb .fast
    rol rdi, ca_tbits
    mov r8, qword [rsi]
    and r8, c_tmask
    cmp r8, c.ref
    jne .fast
.slow:
    mov r8, r13
    mk_ca heap, r8
    mov qword [r10 + 0x8 * r13], r8
    mov qword [rsi], r8
    ; call _trail ; 1, rdi, rsi, r8, 0
    cmp r14, r15
    ja .skip
.trail:
    mov rax, rdi
    mk_cell ref, rax
    mov rdi, qword [rbp + trail]
    mov rsi, qword [rbp + TR]
    mov qword [r8 + 0x8 * rdi], rax
    add rsi, 0x1
    mov qword [rbp + TR], rsi
.skip:
    mov qword [r9 + 0x8 * rdx], r8
    add r13, 0x1
    next
.fast:
    mov rax, qword [rsi]
    mov qword [r9 + 0x8 * rdx], rax
    next
.size: dq $ - _put_unsafe_value

;   PI, Xi
_put_structure:
    mov rcx, rdx
    and rcx, ar_mask
    shr rdx, ar_bits
    mov rax, r13
    add rax, 0x1
    mk_cell str, rax
    mov qword [r9 + 0x8 * rcx], rax
    mov qword [r10 + 0x8 * (r13 + 0x0)], rax
    mk_cc atm, rdx
    mov qword [r10 + 0x8 * (r13 + 0x1)], rdx
    add r13, 0x2
    next
.size: dq $ - _put_structure

;   Xi
_put_list:
    ; and rdx, ar_mask
    mov rax, r13
    mk_cell lis, rax
    mov qword [r9 + 0x8 * rdx], rax
    next
.size: dq $ - _put_list

;   Con, Xi
_put_constant:
    mov rcx, rdx
    and rcx, ar_mask
    shr rdx, ar_bits
    mk_cell con, rdx
    mov qword [r9 + 0x8 * rcx], rdx
    next
.size: dq $ - _put_constant
