:- flag(occurs_check, false).
:- library("fold").
:- library("list").
:- library("format").

% An error can not be thrown when running out of huge integers.
bug :-
    portray_clause(user_output, integers),
    '$integer_shl'(64, 1, N0),
    '$istorage_reserve'(Key),
    foldl('$integer_add'(1), N0, N),
    '$istorage_length'(Key, I),
    '$istorage_insert'(Key, I, N),
    false.
