:- flag(occurs_check, false).
:- library("fold").
:- library("list").
:- library("format").

% An error can not be thrown when running out of atoms.
bug :-
    portray_clause(user_output, atoms),
    '$istorage_reserve'(Key),
    foldl('$integer_add'(1), 1000, N),
    number_chars(N, Cs),
    atom_chars(A, Cs),
    '$istorage_length'(Key, I),
    '$istorage_insert'(Key, I, A),
    false.
