;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Cut instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

;
_cut_block:
    mov qword [rbp + B0], r15
    next
.size: dq $ - _cut_block

;
_cut_neck:
    mov rax, qword [rbp + B0]
    cmp r15, rax
    jbe .next
    mov r15, rax
    test r15, r15
    jz .zero
    jmp .nonz
.zero:
    mov qword [rbp + HB], 0x0
    jmp _tidy_trail
.nonz:
    mov rax, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    add rax, r15
    mov rax, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rax, c_tbits+c_fbits+ca_tbits
    mov qword [rbp + HB], rax
    jmp _tidy_trail
.next:
    next
.size: dq $ - _cut_neck

;   Vn
_get_level:
    mov rcx, qword [rbp + B0]
    mk_cci tiny, rcx
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov r8, r9
    cmp rax, ir.x
    je .out
    add rdx, 0x3
    add rdx, r14
    mov r8, r11
    ; cmp rax, ir.y
    ; je .out
.out:
    mov qword [r8 + 0x8 * rdx], rcx
    next
.size: dq $ - _get_level

;   Vn
_set_level:
    ud2
    next
.size: dq $ - _set_level

;   Vn
_cut_down:
    mov rax, rdx
    and rax, ir_tmask
    shr rdx, ir_tbits
    mov r8, r9
    cmp rax, ir.x
    je .z
    add rdx, 0x3
    add rdx, r14
    mov r8, r11
    ; cmp rax, ir.y
    ; je .out
.z:
    mov rax, qword [r8 + 0x8 * rdx]
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    cmp r15, rax
    jbe .next
    mov r15, rax
    mov rax, qword [rbp + B0]
    cmp r15, rax
    cmovb rax, r15
    mov qword [rbp + B0], rax
    test r15, r15
    jz .zero
    jmp .nonz
.zero:
    mov qword [rbp + HB], 0x0
    jmp _tidy_trail
.nonz:
    mov rax, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    add rax, r15
    mov rax, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rax, c_tbits+c_fbits+ca_tbits
    mov qword [rbp + HB], rax
    jmp _tidy_trail
.next:
    next
.size: dq $ - _cut_down
