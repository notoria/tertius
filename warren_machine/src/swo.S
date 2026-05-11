;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   SwitchOn instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

extern execute_swoc
extern execute_swos

;   N, V, C, L, S
_switch_on_term:
    mov rdi, rdx
    and rdi, ar_mask
    shr rdx, ar_bits
    mk_addr reg, rdi
    call _deref ; 1, rdi, rsi, r8, 2
    mov rax, qword [rsi]
    and rax, c_tmask
    cmp rax, c.ref
    je .out
    shr rdx, swo_bits
    cmp rax, c.con
    je .out
    shr rdx, swo_bits
    cmp rax, c.lis
    je .out
    shr rdx, swo_bits
    ; cmp rax, c.str
    ; je .out
.out:
    and rdx, swo_mask
    sub rbx, 0x8
    test rdx, rdx
    jz _backtrack
    ; sub rdx, 0x1
    lea rbx, qword [rbx + 0x8 * rdx]
    next
.size: dq $ - _switch_on_term

;   N, table
_switch_on_constant:
    mov rax, rdx
    and rax, ar_mask
    shr rdx, ar_bits
    prologue
    ; mov rdx, rdx    ; table
    mov rsi, rax    ; N
    mov rdi, rbp    ; &mut Machine
    call execute_swoc
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.size: dq $ - _switch_on_constant

;   N, table
_switch_on_structure:
    mov rax, rdx
    and rax, ar_mask
    shr rdx, ar_bits
    prologue
    ; mov rdx, rdx    ; table
    mov rsi, rax    ; N
    mov rdi, rbp    ; &mut Machine
    call execute_swos
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.size: dq $ - _switch_on_structure
