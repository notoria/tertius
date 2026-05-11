;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Logger
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

extern _log_insn
extern _log_state

%macro log_insn 0
    mov rax, qword [rbx]
    prologue
    mov rsi, rax ; Insn
    mov rdi, rbp ; &mut Machine
    call _log_insn
    epilogue
%endm

%macro log_state 0
    prologue
    mov rdi, rbp ; &mut Machine
    call _log_state
    epilogue
%endm

