/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    State.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

prolog_flag(F, V) :-
    '$prolog_flag'(get, F, V).

prolog_operator(P, S, N) :-
    '$prolog_ops'(get, Ops),
    '$list_element'(Ops, op(P,S,N)).
