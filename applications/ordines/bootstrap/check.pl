/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Check.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Extralogical.
variable(T) :-
    '$variable'(T).

atomic(T) :-
    '$atomic'(T).

compound(T) :-
    '$compound'(T).

% Extralogical.
nonvariable(T) :-
    '$nonvariable'(T).

% Extralogical.
ground(T) :-
    '$ground'(T).

% Extralogical.
acyclic(T) :-
    '$acyclic'(T).

float(T) :-
    '$float'(T).

integer(T) :-
    '$integer'(T).

atom(T) :-
    '$atom'(T).
