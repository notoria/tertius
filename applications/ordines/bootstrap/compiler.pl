/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Compiler.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$goal_expander'((?-G0), (?-G)) :-
    '$error'('$body'(G0), error(domain_error(query,(?-G0)),'$goal_expander'/2)),
    '$goal_expand'(G0, G).
'$goal_expander'((H:-G0), (H:-G)) :-
    '$error'('$body'(G0), error(domain_error(clause,(H:-G0)),'$goal_expander'/2)),
    '$goal_expand'(G0, G).

'$compile'(Ts) :-
    '$list_foldl'('$$compile', Qs, s(Ts,Es0,Es0), s([],[],[])), !.
    % term_to_chars(Qs, [ops(true),dquote(true)], Cs, ".\n"), '$list_map'(put_char(user_error), Cs), '$stream_flush'(user_error).

'$$compile'(_, s([T|_],_,_), _) :-
    '$variable'(T), !,
    throw(error(instantiation_error,'$compiler'/0)).
'$$compile'(Mode, s([T|Ts],Cs0,Cs), S) :-
    (?-_) = T, !,
    throw(error(unexpected_query(T),'$compiler'/0)),
    Mode = query(T),
    S = s(Ts,Cs0,Cs).
'$$compile'(Mode, s([T|Ts],Cs1,Cs0), S) :-
    (H:-_) = T,
    '$clause'('$compiler'/0, T),
    term_expansion(_,_,_) = H,
    !,
    Cs0 = [],
    '$list_map'('$goal_expander', Cs1, Cs2),
    '$list_map'('$optimize_clause', Cs2, Cs3),
    % term_to_chars([Cs1,Cs2,Cs3],[ops(true),dquote(true)], Ds, " .\n"), '$list_map'('$put_char'(user_error), Ds), '$stream_flush'(user_error),
    '$pdb_compile'(Cs3),
    '$load_term_expansion'(T),
    Mode = compile(Cs1),
    S = s(Ts,Cs,Cs).
'$$compile'(Mode, s([T|Ts],Cs1,Cs0), S) :-
    (H:-_) = T,
    '$clause'('$compiler'/0, T),
    goal_expansion(_,_) = H,
    !,
    Cs0 = [],
    '$list_map'('$goal_expander', Cs1, Cs2),
    '$list_map'('$optimize_clause', Cs2, Cs3),
    % term_to_chars([Cs1,Cs2,Cs3],[ops(true),dquote(true)], Ds, " .\n"), '$list_map'('$put_char'(user_error), Ds), '$stream_flush'(user_error),
    '$pdb_compile'(Cs3),
    '$load_goal_expansion'(T),
    Mode = compile(Cs1),
    S = s(Ts,Cs,Cs).
'$$compile'(Mode, s([],Cs1,Cs0), S) :-
    !,
    Cs0 = [],
    '$list_map'('$goal_expander', Cs1, Cs2),
    '$list_map'('$optimize_clause', Cs2, Cs3),
    % term_to_chars([Cs1,Cs2,Cs3],[ops(true),dquote(true)], Ds, " .\n"), '$list_map'('$put_char'(user_error), Ds), '$stream_flush'(user_error),
    '$pdb_compile'(Cs3),
    Mode = compile(Cs1),
    S = s([],Cs,Cs).
'$$compile'(Mode, s([T|Ts0],Cs,Cs0), S) :-
    call_step(term_expansion(T, _, _), 2, Gs, []),
    Gs = [_|_],
    '$valid_term_expansion'(T, Gs),
    !,
    [term_expansion(T,Ts,Ts0)|_] = Gs,
    Mode = expand(T),
    S = s(Ts,Cs,Cs0).
% '$$compile'(Mode, s([T|Ts],Cs0,Cs), S) :-
%     T = (:-_), !,
%     Mode = unknown_directive(
%     S = s(Ts,Cs0,Cs).
'$$compile'(Mode, s([T|Ts],Cs,Cs0), S) :-
    \+ term_functor(T, (:-)/2),
    !,
    Mode = convert(T),
    S = s([(T:-true)|Ts],Cs,Cs0).
'$$compile'(Mode, s([T|Ts],Cs,Cs0), S) :-
    '$clause'('$compiler'/0, T),
    Mode = shift,
    [T|Cs1] = Cs0,
    S = s(Ts,Cs,Cs1).
