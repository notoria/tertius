/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Number.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

number_chars(N, Cs) :-
    '$list_skip_max'(_, _, Cs, Cs0),
    '$acyclic'(Cs0),
    '$number_chars'(N, Cs).
