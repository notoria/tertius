/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Atom.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

atom_chars(A, Cs) :-
    '$atom_chars'(A, Cs).

% atom_concat(A, B, AB) :-
%     '$atom_concat'(A, B, AB).
atom_concat(A, B, AB) :-
    '$nonvariable'(A),
    '$nonvariable'(B), !,
    '$atom'(A),
    '$atom'(B),
    '$atom_chars'(A, As),
    '$atom_chars'(B, Bs),
    '$list_append'(As, Bs, AsBs),
    '$atom_chars'(AB, AsBs).
atom_concat(A, B, AB) :-
    '$nonvariable'(AB), !,
    '$atom'(AB),
    '$atom_chars'(AB, AsBs),
    '$list_append'(As, Bs, AsBs),
    '$atom_chars'(A, As),
    '$atom_chars'(B, Bs).

atom_length(A, N) :-
    '$atom_length'(A, N).

char_code(Ch, Co) :-
    '$char_code'(Ch, Co).
