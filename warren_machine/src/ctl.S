;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Control instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

extern _br
extern _mm
extern _gc

;   NoP
_allocate:
    mov rcx, rdx
    stck_index .e, .b, .o, rax
    ; mov rdx, 0x0|(('E'|(0x1<<24))<<ar_bits)
    ; mk_cc atm, rdx
    mov rdx, c.con|((cc.atm|((0x0|(('E'|(0x1<<24))<<ar_bits))<<cc_tbits))<<(c_fbits+c_tbits))
    mov qword [r11 + 0x8 * rax], rdx ; Tag
    add rax, 0x1
    mov rdx, r14
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x0)], rdx ; E
    mov r14, rax
    mov rdx, r12
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x1)], rdx ; L
    mov rdx, rcx
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x2)], rdx ; NoP
    add rax, 0x2
    jmp .test
.loop:
    add rax, 0x1
    mov rdx, rax
    mk_ca stack, rdx
    mov qword [r11 + 0x8 * rax], rdx
    sub rcx, 0x1
.test:
    cmp rcx, 0x0
    jnz .loop
    next
.size: dq $ - _allocate

;
_deallocate:
    mov r12, qword [r11 + 0x8 * (r14 + 0x1)] ; L
    shr r12, c_tbits+c_fbits+cc_tbits+cci_tbits
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov r14, qword [r11 + 0x8 * (r14 + 0x0)] ; E
    shr r14, c_tbits+c_fbits+cc_tbits+cci_tbits
    next
.size: dq $ - _deallocate

;   NoP, PA
_call:
    mov rax, (1<<p.addr_bits)-1
    and rax, rdx
    cmp r14, r15
    jbe .skip
    shr rdx, p.addr_bits
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (r14 + 0x2)], rdx
.skip:
    mov r12, rbx    ; L <- P
    prologue
    mov rsi, rax    ; PA
    mov rdi, rbp    ; &mut Machine
    call _br
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.size: dq $ - _call

;   PA
_execute:
    ; shr rdx, pa_tbits
    ; mov rax, rdx
    ; and rax, ar_mask
    ; mov byte [rbp + NoA], al
    ;; mov rax, (1<<p.addr_bits)-1
    ;; and rdx, rax
    prologue
    mov rsi, rdx    ; PA
    mov rdi, rbp    ; &mut Machine
    call _br
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.size: dq $ - _execute

;
_return:
    sub rbx, 0x8
    jmp _backtrack
.size: dq $ - _return

;
_proceed:
    mov rbx, r12    ; P <- L
    next
.size: dq $ - _proceed
