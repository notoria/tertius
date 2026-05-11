/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Extralogical.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% (==)/2, (\==)/2

sort(Es0, Es) :-
    '$sort'(@<, Es0, Es).

variant(T0, T1) :-
    '$variant'(T0, T1).

'$$subsumes'(General, Specific) :-
    '$unique_variables'(Specific, SVs0),
    General = Specific,
    '$unique_variables'(SVs0, SVs1),
    SVs0 == SVs1.

subsumes(General, Specific) :-
   \+ \+ '$$subsumes'(General, Specific).

copy(T, U) :-
    '$copy'(T, U).
