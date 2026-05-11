;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   WAM ancillary operations
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

extern _unify
extern _bind

;;
_backtrack:
    ;; mov byte [rbp + fail], true
    ;; jmp _halt
    test r15, r15
    jz .halt
.next:
    mov byte [rbp + fail], true
    log_state
    mov byte [rbp + fail], false
    mov rax, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    add rax, r15
    mov rbx, qword [r11 + 0x8 * (rax + 0x4)] ; P
    shr rbx, c_tbits+c_fbits+cc_tbits+cci_tbits
    shl rbx, 0x3
    add rbx, qword [rbp + code]
    mov rax, qword [r11 + 0x8 * (rax + 0x7)] ; B0
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov qword [rbp + B0], rax
    ; next
    log_insn
    mov rax, qword [rbx]
    add rbx, 0x8
    mov rdx, rax
    and rax, i_tmask
    shr rdx, i_tbits+i_fbits
    jmp qword [table + 0x8 * rax]
.halt:
    mov byte [rbp + fail], true
    jmp _halt

;   rdi: Addr -> rdi: Addr, rsi: &Cell
_deref: ; 1, rdi, rsi, r8, 2
    mov rsi, rdi
    and rsi, ca_tmask
    mov r8, r9
    cmp rsi, ca.reg
    je .strg
    mov r8, r10
    cmp rsi, ca.heap
    je .strg
    mov r8, r11
    cmp rsi, ca.stack
    je .strg
    ud2
.strg:
    mov rsi, rdi
    shr rsi, ca_tbits
    lea rsi, qword [r8 + 0x8 * rsi]
    mov r8, qword [rsi]
    and r8, c_tmask
    cmp r8, c.ref
    jne .out
    mov r8, qword [rsi]   ; not nice
    shr r8, c_tbits+c_fbits
    cmp rdi, r8
    je .out
    mov rdi, r8
    jmp _deref
.out:
    ret

;   rdi: Addr -> rdi: &Cell
_store: ; 1, rdi, rsi, r8, 1
    mov rsi, rdi
    and rsi, ca_tmask
    mov r8, r9
    cmp rsi, ca.reg
    je .out
    mov r8, r10
    cmp rsi, ca.heap
    je .out
    mov r8, r11
    cmp rsi, ca.stack
    je .out
    ud2
.out:
    shr rdi, ca_tbits
    lea rdi, qword [r8 + 0x8 * rdi]
    ret

;   rdi: Addr -> ()
_trail: ; 1, rdi, rsi, r8, 0
    ror rdi, ca_tbits
    mov rsi, qword [rbp + HB]
    mk_addr heap, rsi
    ror rsi, ca_tbits
    cmp rdi, rsi
    jb .save
    mov rsi, r13
    mk_addr heap, rsi
    ror rsi, ca_tbits
    cmp rsi, rdi
    jae .out
    mov rsi, r15
    mk_addr stack, rsi
    ror rsi, ca_tbits
    cmp rdi, rsi
    jae .out
    ; jmp .save
.save:
    rol rdi, ca_tbits
    mk_cell ref, rdi
    mov r8, rdi
    mov rdi, qword [rbp + trail]
    mov rsi, qword [rbp + TR]
    mov qword [rdi + 0x8 * rsi], r8
    add rsi, 0x1
    mov qword [rbp + TR], rsi
.out:
    ret

;   rdi: TR0 -> ()
_unwind_trail: ; 1, rdi, rsi, r8, rcx, 0
    mov qword [rbp + H], r13
    mov qword [rbp + E], r14
    mov qword [rbp + B], r15
    mov r13, qword [rbp + trail]
    mov r14, rdi
    mov r15, qword [rbp + TR]
    jmp .test
.loop:
    mov rcx, qword [r13 + 0x8 * r14]
    mov rdi, rcx
    shr rdi, c_tbits+c_fbits
    call _store ; 1, rdi, rsi, r8, 1
    mov qword [rdi], rcx
    add r14, 0x1
.test:
    cmp r14, r15
    jne .loop
    mov r15, qword [rbp + B]
    mov r14, qword [rbp + E]
    mov r13, qword [rbp + H]
    ret

;;
_tidy_trail:
    mov rax, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    add rax, r15
    mov rcx, qword [r11 + 0x8 * (rax + 0x5)] ; i
    shr rcx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov rsi, qword [rbp + trail]
    mov rdi, qword [rbp + TR]
    mov r9, qword [rbp + HB]
    mk_addr heap, r9 ; HB
    ror r9, ca_tbits
    mov r10, r13
    mk_addr heap, r10 ; H
    ror r10, ca_tbits
    mov r11, r15
    mk_addr stack, r11 ; B
    ror r11, ca_tbits
    jmp .test
.loop:
    mov rdx, qword [rsi + 0x8 * rcx]
    shr rdx, c_tbits+c_fbits
    ror rdx, ca_tbits
    cmp rdx, r9
    jb .skip
    cmp r10, rdx
    jae .swap
    cmp rdx, r11
    jae .swap
    jmp .skip
.swap:
    sub rdi, 0x1
    mov rax, qword [rsi + 0x8 * rdi]
    mov qword [rsi + 0x8 * rcx], rax
    jmp .test
.skip:
    add rcx, 0x1
    ; jmp .test
.test:
    cmp rcx, rdi
    jb .loop
    mov qword [rbp + TR], rdi
    mov r9, qword [rbp + regs]
    mov r10, qword [rbp + heap]
    mov r11, qword [rbp + stck]
    next
