;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Choice instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

;   L'
_try_me_else:
    mov r10, rdx
    stck_index .e, .b, .o, rax
    ; mov rdx, 0x0|(('B'|(0x1<<24))<<ar_bits)
    ; mk_cc atm, rdx
    mov rdx, c.con|((cc.atm|((0x0|(('B'|(0x1<<24))<<ar_bits))<<cc_tbits))<<(c_fbits+c_tbits))
    mov qword [r11 + 0x8 * rax], rdx ; Tag
    add rax, 0x1
    mov r8, r15
    mov r15, rax
    movzx rcx, byte [rbp + NoA]
    mov rdx, rcx
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x0)], rdx ; NoA
;    xor rsi, rsi
;    jmp .test
;.loop:
;    mov rdx, qword [r9 + 0x8 * rsi]
;    add rsi, 0x1
;    add rax, 0x1
;    mov qword [r11 + 0x8 * rax], rdx
;    sub rcx, 0x1
;.test:
;    cmp rcx, 0x0
;    jnz .loop
    mov rsi, r9
    lea rdi, qword [r11 + 0x8 * (rax + 0x1)]
    add rax, rcx
    rep movsq
    mov rdx, r14
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x1)], rdx ; E
    mov rdx, r12
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x2)], rdx ; L
    mov rdx, r8
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x3)], rdx ; B
    mov rdx, rbx
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    sub rdx, 0x1
    add rdx, r10
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x4)], rdx ; L'
    mov r10, qword [rbp + heap]
    mov rdx, qword [rbp + TR]
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x5)], rdx ; TR
    mov rdx, r13
    mk_ca heap, rdx
    mov qword [r11 + 0x8 * (rax + 0x6)], rdx ; H
    mov rdx, qword [rbp + B0]
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x7)], rdx ; B0
    mov qword [rbp + HB], r13
    next
.size: dq $ - _try_me_else

;   L'
_retry_me_else:
    mov r10, rdx
    mov rax, r15
    mov rcx, qword [r11 + 0x8 * (rax + 0x0)] ; NoA
    shr rcx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov byte [rbp + NoA], cl
;    xor rsi, rsi
;    jmp .test
;.loop:
;    add rax, 0x1
;    mov rdx, qword [r11 + 0x8 * rax]
;    mov qword [r9 + 0x8 * rsi], rdx
;    add rsi, 0x1
;    sub rcx, 0x1
;.test:
;    cmp rcx, 0x0
;    jne .loop
    lea rsi, qword [r11 + 0x8 * (rax + 0x1)]
    mov rdi, r9
    add rax, rcx
    rep movsq
    mov rdx, qword [r11 + 0x8 * (rax + 0x1)] ; E
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r14, rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x2)] ; L
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r12, rdx
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov rdx, rbx
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    sub rdx, 0x1
    add rdx, r10
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x4)], rdx ; L'
    mov r10, qword [rbp + heap]
    mov rdx, qword [r11 + 0x8 * (rax + 0x5)] ; TR
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov rdi, rdx
    call _unwind_trail ; 1, rdi, rsi, r8, rcx, 0
    mov qword [rbp + TR], rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rdx, c_tbits+c_fbits+ca_tbits
    mov r13, rdx
    mov qword [rbp + HB], r13
    next
.size: dq $ - _retry_me_else

;
_trust_me:
    mov rax, r15
    mov rcx, qword [r11 + 0x8 * (rax + 0x0)] ; NoA
    shr rcx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov byte [rbp + NoA], cl
;    xor rsi, rsi
;    jmp .test
;.loop:
;    add rax, 0x1
;    mov rdx, qword [r11 + 0x8 * rax]
;    mov qword [r9 + 0x8 * rsi], rdx
;    add rsi, 0x1
;    sub rcx, 0x1
;.test:
;    cmp rcx, 0x0
;    jne .loop
    lea rsi, qword [r11 + 0x8 * (rax + 0x1)]
    mov rdi, r9
    add rax, rcx
    rep movsq
    mov rdx, qword [r11 + 0x8 * (rax + 0x1)] ; E
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r14, rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x2)] ; L
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r12, rdx
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov rdx, qword [r11 + 0x8 * (rax + 0x3)] ; B
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r15, rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x5)] ; TR
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov rdi, rdx
    call _unwind_trail ; 1, rdi, rsi, r8, rcx, 0
    mov qword [rbp + TR], rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rdx, c_tbits+c_fbits+ca_tbits
    mov r13, rdx
    xor rax, rax
    test r15, r15
    jz .hb
    mov rax, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    add rax, r15
    mov rax, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rax, c_tbits+c_fbits+ca_tbits
.hb:
    mov qword [rbp + HB], rax
    next
.size: dq $ - _trust_me

;   L'
_try:
    mov r10, rdx
    stck_index .e, .b, .o, rax
    ; mov rdx, 0x0|(('B'|(0x1<<24))<<ar_bits)
    ; mk_cc atm, rdx
    mov rdx, c.con|((cc.atm|((0x0|(('B'|(0x1<<24))<<ar_bits))<<cc_tbits))<<(c_fbits+c_tbits))
    mov qword [r11 + 0x8 * rax], rdx ; Tag
    add rax, 0x1
    mov r8, r15
    mov r15, rax
    movzx rcx, byte [rbp + NoA]
    mov rdx, rcx
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x0)], rdx ; NoA
;    xor rsi, rsi
;    jmp .test
;.loop:
;    mov rdx, qword [r9 + 0x8 * rsi]
;    add rsi, 0x1
;    add rax, 0x1
;    mov qword [r11 + 0x8 * rax], rdx
;    sub rcx, 0x1
;.test:
;    cmp rcx, 0x0
;    jnz .loop
    mov rsi, r9
    lea rdi, qword [r11 + 0x8 * (rax + 0x1)]
    add rax, rcx
    rep movsq
    mov rdx, r14
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x1)], rdx ; E
    mov rdx, r12
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x2)], rdx ; L
    mov rdx, r8
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x3)], rdx ; B
    mov rdx, rbx
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x4)], rdx ; P
    mov rdx, qword [rbp + TR]
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x5)], rdx ; TR
    mov rdx, r13
    mk_ca heap, rdx
    mov qword [r11 + 0x8 * (rax + 0x6)], rdx ; H
    mov rdx, qword [rbp + B0]
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x7)], rdx ; B0
    mov qword [rbp + HB], r13
    sub r10, 0x1
    shl r10, 0x3
    add rbx, r10 ; += L'-1
    mov r10, qword [rbp + heap]
    next
.size: dq $ - _try

;   L'
_retry:
    push rdx
    mov rax, r15
    mov rcx, qword [r11 + 0x8 * (rax + 0x0)] ; NoA
    shr rcx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov byte [rbp + NoA], cl
;    xor rsi, rsi
;    jmp .test
;.loop:
;    add rax, 0x1
;    mov rdx, qword [r11 + 0x8 * rax]
;    mov qword [r9 + 0x8 * rsi], rdx
;    add rsi, 0x1
;    sub rcx, 0x1
;.test:
;    cmp rcx, 0x0
;    jne .loop
    lea rsi, qword [r11 + 0x8 * (rax + 0x1)]
    mov rdi, r9
    add rax, rcx
    rep movsq
    mov rdx, qword [r11 + 0x8 * (rax + 0x1)] ; E
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r14, rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x2)] ; L
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r12, rdx
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov rdx, rbx
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x4)], rdx ; P
    mov rdx, qword [r11 + 0x8 * (rax + 0x5)] ; TR
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov rdi, rdx
    call _unwind_trail ; 1, rdi, rsi, r8, rcx, 0
    mov qword [rbp + TR], rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rdx, c_tbits+c_fbits+ca_tbits
    mov r13, rdx
    mov qword [rbp + HB], r13
    pop rax
    sub rax, 0x1
    shl rax, 0x3
    add rbx, rax ; += L'-1
    next
.size: dq $ - _retry

;   L'
_trust:
    push rdx
    mov rax, r15
    mov rcx, qword [r11 + 0x8 * (rax + 0x0)] ; NoA
    shr rcx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov byte [rbp + NoA], cl
;    xor rsi, rsi
;    jmp .test
;.loop:
;    add rax, 0x1
;    mov rdx, qword [r11 + 0x8 * rax]
;    mov qword [r9 + 0x8 * rsi], rdx
;    add rsi, 0x1
;    sub rcx, 0x1
;.test:
;    cmp rcx, 0x0
;    jne .loop
    lea rsi, qword [r11 + 0x8 * (rax + 0x1)]
    mov rdi, r9
    add rax, rcx
    rep movsq
    mov rdx, qword [r11 + 0x8 * (rax + 0x1)] ; E
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r14, rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x2)] ; L
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r12, rdx
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov rdx, qword [r11 + 0x8 * (rax + 0x3)] ; B
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov r15, rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x5)] ; TR
    shr rdx, c_tbits+c_fbits+cc_tbits+cci_tbits
    mov rdi, rdx
    call _unwind_trail ; 1, rdi, rsi, r8, rcx, 0
    mov qword [rbp + TR], rdx
    mov rdx, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rdx, c_tbits+c_fbits+ca_tbits
    mov r13, rdx
    xor rax, rax
    test r15, r15
    jz .hb
    mov rax, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr rax, c_tbits+c_fbits+cc_tbits+cci_tbits
    add rax, r15
    mov rax, qword [r11 + 0x8 * (rax + 0x6)] ; H
    shr rax, c_tbits+c_fbits+ca_tbits
.hb:
    mov qword [rbp + HB], rax
    pop rax
    sub rax, 0x1
    shl rax, 0x3
    add rbx, rax ; += L'-1
    next
.size: dq $ - _trust
