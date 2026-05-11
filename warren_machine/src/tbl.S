;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Jump Table
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

section .data

align 0x1000
table:
    dq _halt
    ;   Put instructions
    dq _put_variable
    dq _put_value
    dq _put_unsafe_value
    dq _put_structure
    dq _put_list
    dq _put_constant
    ;   Get instructions
    dq _get_variable
    dq _get_value
    dq _get_structure
    dq _get_list
    dq _get_constant
    ;   Set instructions
    dq _set_variable
    dq _set_value
    dq _set_local_value
    dq _set_constant
    dq _set_void
    ;   Unify instructions
    dq _unify_variable
    dq _unify_value
    dq _unify_local_value
    dq _unify_constant
    dq _unify_void
    ;   Control instructions
    dq _allocate
    dq _deallocate
    dq _call
    dq _execute
    dq _return
    dq _proceed
    ;   Choice instructions
    dq _try_me_else
    dq _retry_me_else
    dq _trust_me
    dq _try
    dq _retry
    dq _trust
    ;   SwitchOn instructions
    dq _switch_on_term
    dq _switch_on_constant
    dq _switch_on_structure
    ;   Cut instructions
    dq _cut_block
    dq _cut_neck
    dq _get_level
    dq _set_level
    dq _cut_down
