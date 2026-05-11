;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Function Perilogues
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

%macro prologue 0
    mov qword [rbp + B], r15
    mov qword [rbp + E], r14
    mov qword [rbp + H], r13
    sub r12, qword [rbp + code]
    shr r12, 0x3
    mov qword [rbp + L], r12
    sub rbx, qword [rbp + code]
    shr rbx, 0x3
    mov qword [rbp + P], rbx
%endm

%macro epilogue 0
    mov rbx, qword [rbp + P]
    shl rbx, 0x3
    add rbx, qword [rbp + code]
    mov r12, qword [rbp + L]
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov r13, qword [rbp + H]
    mov r14, qword [rbp + E]
    mov r15, qword [rbp + B]
    mov r9, qword [rbp + regs]
    mov r10, qword [rbp + heap]
    mov r11, qword [rbp + stck]
%endm
