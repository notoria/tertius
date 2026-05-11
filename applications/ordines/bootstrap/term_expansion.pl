/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Term Expansion.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$te_load'(C) :-
    '$variable'(C),
    throw(error(instantiation_error,'$te_load'/1)).
'$te_load'(C) :-
    '$te_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, C),
    %% '$istorage_remove'(Key, Idx, C),
    '$istorage_list'(fifo, Key, Cs, []),
    '$pdb_delink',
    '$pdb_remove'([term_expansion/3]),
    '$pdb_compile'(Cs).

'$te'(_, TEs) :-
    '$list_skip_max'(_, _, TEs, Tail),
    '$term_functor'(Tail, N, A),
    []/0 \= N/A, !,
    false.
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,_,Ts)),
    nonvariable(Ts),
    throw(error(expansion_uninstantiation(T0,Ts),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,Ts0,Ts)),
    '$list_skip_max'(_, _, Ts0, Ts1),
    Ts1 \== Ts,
    throw(error(expansion_bindings(T0,Ts0,Ts),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(T,_,_)),
    \+ subsumes(T, T0),
    throw(error(expansion_uninstantiation(T0,T),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,Ts,[])),
    \+ acyclic(Ts),
    throw(error(expansion_cycle(T0,Ts),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,Ts,[])),
    '$list_element'(Ts, V),
    variable(V),
    throw(error(expansion_variable(T0,Ts),_)).
'$te'(T0, [term_expansion(_,Ts0,[]),term_expansion(_,Ts1,[])|_]) :-
    throw(error(expansion_multiple(T0,Ts0,Ts1),_)).
'$te'(_, [_]) :-
    !.
'$te'(T, TEs) :-
    TEs = [_|_],
    throw(error(unreachable_error(T-TEs),_)).

'$term_expand'(T0, _) :-
    '$variable'(T0), !,
    throw(error(instantiation_error,'$term_expand'/2)).
'$term_expand'(T0, Ts) :-
    call_step(term_expansion(T0, _, _), 2, Gs, []),
    Gs = [_|_],
    '$te'(T0, Gs), !,
    [term_expansion(T0,Ts0,[])] = Gs,
    '$list_map'('$term_expand', Ts0, Tss0),
    '$list_append'(Tss0, Ts).
'$term_expand'(T, [T]).

expand_term(T0, T) :-
    '$term_expand'(T0, Ts),
    '$list_element'(Ts, T).

?-
    \+ '$pdb_contains'('$te_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'(
        [('$te_storage'(Key) :- true),(term_expansion(_,_,_):-false)]
    ).
