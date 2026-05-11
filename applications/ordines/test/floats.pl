:- flag(occurs_check, false).
:- library("fold").
:- library("list").
:- library("format").

% An error can not be thrown when running out of floats.
bug :-
    portray_clause(user_output, floats),
    '$istorage_reserve'(Key),
    foldl('$float_add'(1.0), 0.0, F),
    '$istorage_length'(Key, I),
    '$istorage_insert'(Key, I, F),
    false.
