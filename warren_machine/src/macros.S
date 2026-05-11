;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Macros
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

%macro stck_index 4
    cmp r14, r15
    ja %1
    cmp r14, r15
    jb %2
    xor %4, %4
    cmp r14, r15
    je %3
%2: ; b
    mov %4, qword [r11 + 0x8 * (r15 + 0x0)] ; NoA
    shr %4, c_tbits+c_fbits+cc_tbits+cci_tbits
    add %4, 0x8
    add %4, r15
    jmp %3
%1: ; e
    mov %4, qword [r11 + 0x8 * (r14 + 0x2)] ; NoP
    shr %4, c_tbits+c_fbits+cc_tbits+cci_tbits
    add %4, 0x3
    add %4, r14
    ; jmp %3
%3:
%endm
