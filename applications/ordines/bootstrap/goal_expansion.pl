/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Goal Expansion.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$ge_load'(C) :-
    '$variable'(C),
    throw(error(instantiation_error,'$ge_load'/1)).
'$ge_load'(C) :-
    '$ge_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, C),
    %% '$istorage_remove'(Key, Idx, C),
    '$istorage_list'(fifo, Key, Cs, []),
    '$pdb_delink',
    '$pdb_remove'([goal_expansion/2]),
    '$pdb_compile'(Cs).

'$ge'(_, GEs) :-
    '$list_skip_max'(_, _, GEs, Tail),
    '$term_functor'(Tail, N, A),
    []/0 \= N/A, !,
    false.
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(G,_)),
    \+ subsumes(G, G0),
    throw(error(expansion_uninstantiation(G0,G),_)).
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(G0,G)),
    \+ acyclic(G),
    throw(error(expansion_cycle(G0,G),_)).
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(_,V)),
    variable(V),
    throw(error(expansion_variable(G0,V),_)).
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(G0,G)),
    \+ catch('$body'(G), _, false),
    throw(error(expansion_body(G0,G),_)).
'$ge'(G, [goal_expansion(_,G0),goal_expansion(_,G1)|_]) :-
    throw(error(expansion_multiple(G,G0,G1),_)).
'$ge'(_, [_]) :-
    !.
'$ge'(G, GEs) :-
    GEs = [_|_],
    throw(error(unreachable_error(G-GEs),_)).

'$goal_expand'(G0, _) :-
    '$variable'(G0), !,
    throw(error(instantiation_error,'$goal_expand'/2)).
'$goal_expand'(G0, G) :-
    call_step(goal_expansion(G0, _), 2, Gs, []),
    Gs = [_|_],
    '$ge'(G0, Gs), !,
    [goal_expansion(G0,G1)] = Gs,
    '$goal_expand'(G1, G).
'$goal_expand'((G0,G1), G) :-
    !,
    '$goal_expand'(G0, G2),
    '$goal_expand'(G1, G3),
    G = (G2,G3).
'$goal_expand'((G0;G1), G) :-
    !,
    '$goal_expand'(G0, G2),
    '$goal_expand'(G1, G3),
    G = (G2;G3).
'$goal_expand'((G0->G1), G) :-
    !,
    '$goal_expand'(G0, G2),
    '$goal_expand'(G1, G3),
    G = (G2->G3).
'$goal_expand'(G, G).

expand_goal(G0, G) :-
    '$goal_expand'(G0, G).

?-
    \+ '$pdb_contains'('$ge_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'(
        [('$ge_storage'(Key) :- true),(goal_expansion(_,_):-false)]
    ).
