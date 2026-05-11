/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control 2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% call(T) :-
%     term_functor(T, N/A), '$write_atomic'(user_error, 'the first'), '$put_char'(user_error, '\n'), '$stream_flush'(user_error),
%     '$solve'(T).

'$solve'(T) :-
    '$goal_from_term'(T, G),
    catch(catch('$$solve'(G), cut, false), err(E), throw(E)).

'$$solve'(G0) :-
    '$term_functor'(G0, call, A),
    A @> 0, !,
    F = call/A,
    G0 =.. [call|As],
    '$term_from_call'(F, As, T),
    catch('$goal_from_term'(T, G1), error(E,_), throw(error(E,F))),
    '$optimize_body'(G1, G),
    catch('$$solve'(G), cut, false).
'$$solve'(true) :-
    !,
    true.
'$$solve'(false) :-
    !,
    false.
'$$solve'(!).
'$$solve'(!) :-
    throw(cut).
'$$solve'((G0,G)) :-
    !,
    '$$solve'(G0),
    '$$solve'(G).
'$$solve'((G0->G;_)) :-
    catch('$$solve'(G0), cut, false), !,
    '$$solve'(G).
'$$solve'((G;_)) :-
    \+ subsumes((_->_), G),
    '$$solve'(G).
'$$solve'((_;G)) :-
    !,
    '$$solve'(G).
'$$solve'((G0->G)) :-
    !,
    catch('$$solve'(G0), cut, false), !,
    '$$solve'(G).
'$$solve'(once(G)) :-
    !,
    '$$solve'(call(G)), !.
% '$$solve'(catch(G, E, R)) :-
%     !,
%     catch('$solve'(call(G)), err(E), '$solve'(call(R))).
% '$$solve'(throw(E)) :-
%     !,
%     throw(err(E)).
'$$solve'(G) :-
    catch(G, E, throw(err(E))).

'$goal_from_term'(T, G) :-
    '$body'(T), !,
    G = T.
'$goal_from_term'(T, _) :-
    throw(error(type_error(callable,T),_)).

'$term_from_call'(F, [T0|_], _) :-
    variable(T0),
    throw(error(instantiation_error,F)).
'$term_from_call'(F, [T0|_], _) :-
    '$term_functor'(T0, N, _),
    \+ atom(N),
    throw(error(type_error(callable,T0),F)).
'$term_from_call'(_, [T0|As0], T) :-
    T0 =.. As1,
    '$list_append'(As1, As0, As),
    T =.. As.
