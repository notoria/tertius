/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Bindings.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$binding_quotient'(N, Cs) :-
    N @= 0, !,
    Cs = [].
'$binding_quotient'(N, Cs) :-
    '$integer_chars'(N, Cs).

% Type, Integer, Name.
'$binding_tin'(fabricated, I, N) :-
    '$integer_ddqr'(floor, I, 26, Q, R),
    '$integer_add'(0'A, R, L0),
    '$char_code'(L, L0),
    '$binding_quotient'(Q, Cs),
    '$atom_chars'(N, ['_',L|Cs]).
'$binding_tin'(numbervars, I, N) :-
    '$integer_ddqr'(floor, I, 26, Q, R),
    '$integer_add'(0'A, R, L0),
    '$char_code'(L, L0),
    '$binding_quotient'(Q, Cs),
    '$atom_chars'(N, [L|Cs]).
'$binding_tin'(numericals, I, N) :-
    '$integer_chars'(I, Cs),
    '$atom_chars'(N, ['_'|Cs]).

'$binding_name'(Type, Ns0, N, I0, I) :-
    '$binding_tin'(Type, I0, N),
    '$list_map'(@\=(N), Ns0), !,
    '$integer_add'(1, I0, I).
'$binding_name'(Type, Ns0, N, I0, I) :-
    '$integer_add'(1, I0, I1),
    '$binding_name'(Type, Ns0, N, I1, I).

'$binding_names'(_, Ts0, _, T, I0, I, TNs0, TNs) :-
    '$list_element'(Ts0, T0), T0 == T, !,
    I = I0,
    TNs = TNs0.
'$binding_names'(Type, _, Ns0, T, I0, I, [N=T|TNs], TNs) :-
    '$binding_name'(Type, Ns0, N, I0, I).

'$foldl'(_G__3, [], S, S, T, T).
'$foldl'(G__3, [E|Es], S0, S, T0, T) :-
    call(G__3, E, S0, S1, T0, T1),
    '$foldl'(G__3, Es, S1, S, T1, T).

'$binding_names'(Type, Ts0, Ns0, Ts, TNs0, TNs) :-
    call('$foldl'('$binding_names'(Type, Ts0, Ns0), Ts, 0, _), TNs0, TNs).

'$bindings_extract'([], [], [], []).
'$bindings_extract'([N=T|TNs0], VNs, CNs, TNs) :-
    '$variable'(T), !,
    VNs = [N=T|VNs0],
    '$bindings_extract'(TNs0, VNs0, CNs, TNs).
'$bindings_extract'([N=T|TNs0], VNs, CNs, TNs) :-
    \+ '$acyclic'(T), !,
    % '$term_cycles'(T, Cs),
    % '$list_element'(Cs, C), T == C, !,
    CNs = [N=T|CNs0],
    '$bindings_extract'(TNs0, VNs, CNs0, TNs).
'$bindings_extract'([N=T|TNs0], VNs, CNs, [N=T|TNs]) :-
    '$bindings_extract'(TNs0, VNs, CNs, TNs).

'$bindings_simplify'(Cs0, C, S0, S) :-
    '$descendants'(C, Cs1),
    '$list_element'(Cs0, C0),
    '$list_element'(Cs1, C1),
    C0 == C1, !,
    S = S0.
'$bindings_simplify'(_, C, [C|S], S).

% '$bindings_simplify'([], []).
% '$bindings_simplify'([C0|Cs0], Cs) :-
%     '$term_descendants'(C0, Cs1),
%     '$list_element'(Cs0, C1),
%     '$list_element'(Cs1, C),
%     C1 == C, !,
%     '$bindings_simplify'(Cs0, Cs).
% '$bindings_simplify'([C|Cs0], [C|Cs]) :-
%     '$bindings_simplify'(Cs0, Cs).

'$binding_equation'(N=T, V=T, N=V).
