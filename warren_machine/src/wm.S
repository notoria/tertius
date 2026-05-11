bits 64
default rel

; Register Allocation
; rbx: P
; r12: L
; r13: H
; r14: E
; r15: B
;  r9: regs
; r10: heap
; r11: stck

%include "fp.S"
%include "log.S"

%macro next 0
    ;; jmp _halt
    log_state
    log_insn
    mov rax, qword [rbx]
    add rbx, 0x8
    mov rdx, rax
    and rax, i_tmask
    shr rdx, i_tbits+i_fbits
    jmp qword [table + 0x8 * rax]
%endm

%include "constants.S"

section .text

global _entry
_entry:
    push rbp
    push rsi
    push r12
    push r13
    push r14
    push r15
    mov rbp, rdi
    epilogue
    call _wm
    prologue
    pop r15
    pop r14
    pop r13
    pop r12
    pop rsi
    pop rbp
    ret
.size: dq $ - _entry

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Warren Abstract Machine
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; _wm0:
;     mov rax, [rsi]
;     add rsi, 0x8
;     mov rdx, rax
;     and rax, i_tmask
;     shr rdx, i_tbits+i_fbits
;     jmp qword [table + 0x8 * rax]
; .size: dq $ - _wm0
; 
; _wm1:
;     lodsq
;     mov rdx, rax
;     and rax, i_tmask
;     shr rdx, i_tbits+i_fbits
;     jmp qword [table + 0x8 * rax]
; .size: dq $ - _wm1

_wm:
    next
    ;; mov rax, qword [rbx]
    ;; add rbx, 0x8
    ;; mov rdx, rax
    ;; and rax, i_tmask
    ;; shr rdx, i_tbits+i_fbits
    ;; jmp qword [table + 0x8 * rax]
.size: dq $ - _wm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

%include "ops.S"

global _halt
global _put_variable
global _put_value
global _put_unsafe_value
global _put_structure
global _put_list
global _put_constant
global _get_variable
global _get_value
global _get_structure
global _get_list
global _get_constant
global _set_variable
global _set_value
global _set_local_value
global _set_constant
global _set_void
global _unify_variable
global _unify_value
global _unify_local_value
global _unify_constant
global _unify_void
global _allocate
global _deallocate
global _call
global _execute
global _return
global _proceed
global _try_me_else
global _retry_me_else
global _trust_me
global _try
global _retry
global _trust
global _switch_on_term
global _switch_on_constant
global _switch_on_structure
global _cut_block
global _cut_neck
global _get_level
global _set_level
global _cut_down

%include "macros.S" ; mac?
%include "hlt.S"
%include "put.S"
%include "get.S"
%include "set.S"
%include "uni.S"
%include "ctl.S"
%include "chc.S"
%include "swo.S"
%include "cut.S"
%include "tbl.S"
