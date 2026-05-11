/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Term.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

term_atomic(T) :-
    '$term_atomic'(T).

term_compound(T) :-
    '$term_compound'(T).

term_compare(R, T, U) :-
    '$term_compare'(R, T, U, _, _).

=..(Term, As) :-
    '$term_variable'(Term),
    '$term_variable'(As), !,
    throw(error(instantiation_error,(=..)/2)).
% =..(Term, As0) :-
%     '$term_variable'(Term),
%     '$skip_max_list'(_, _, As0, As),
%     '$term_variable'(As), !,
%     throw(error(instantiation_error,(=..)/2)).
% =..(Term, As0) :-
%     '$skip_max_list'(_, _, As0, As),
%     '$term_bound'(As),
%     As @\= [], !,
%     throw(error(type_error(list,As0),(=..)/2)).
=..(Term, [A|_]) :-
    '$term_variable'(Term),
    '$term_variable'(A), !,
    throw(error(instantiation_error,(=..)/2)).
=..(Term, [A|_]) :-
    '$term_variable'(Term),
    \+ '$term_atomic'(A), !,
    throw(error(type_error(atomic,A),(=..)/2)).
=..(Term, [A|As]) :-
    '$term_variable'(Term),
    \+ '$atom'(A),
    '$term_bound'(As),
    As \= [], !,
    % \+ '$tcmp'(=, As, [], _, _), !,
    throw(error(type_error(atom,A),(=..)/2)).
% =..(Term, [A|As]) :-
%     '$term_variable'(Term), !,
%     '$skip_max_list'(N, _, As, []),
%     '$univ'(Term, A, N, As, []).
=..(Term, [N|As]) :-
    '$term_univ'(Term, [N|As]).

arg(N, F, A) :-
    '$term_variable'(N), !,
    throw(error(instantiation_error,arg/3)).
arg(N, F, A) :-
    '$term_variable'(F), !,
    throw(error(instantiation_error,arg/3)).
arg(N, F, A) :-
    \+ '$integer'(N), !,
    throw(error(type_error(integer,N),arg/3)).
arg(N, F, A) :-
    \+ '$term_compound'(F), !,
    throw(error(type_error(compound,F),arg/3)).
arg(N0, F, A) :-
    '$integer_add'(N, 1, N0),
    '$term_arg0'(get, N, F, A).

arg0(N, F, A) :-
    '$term_variable'(N), !,
    throw(error(instantiation_error,arg0/3)).
arg0(N, F, A) :-
    '$term_variable'(F), !,
    throw(error(instantiation_error,arg0/3)).
arg0(N, F, A) :-
    \+ '$integer'(N), !,
    throw(error(type_error(integer,N),arg0/3)).
arg0(N, F, A) :-
    \+ '$term_compound'(F), !,
    throw(error(type_error(compound,F),arg0/3)).
arg0(N, F, A) :-
    '$term_arg0'(get, N, F, A).

term_functor(F, A, _) :-
    '$term_variable'(F),
    '$term_variable'(A), !,
    throw(error(instantiation_error,term_functor/3)).
term_functor(F, _, N) :-
    '$term_variable'(F),
    '$term_variable'(N), !,
    throw(error(instantiation_error,term_functor/3)).
term_functor(F, A, _) :-
    '$term_variable'(F),
    '$term_bound'(A),
    \+ '$term_atomic'(A), !,
    throw(error(type_error(atomic,A),term_functor/3)).
term_functor(F, _, N) :-
    '$term_variable'(F),
    '$term_bound'(N),
    \+ '$integer'(N), !,
    throw(error(type_error(integer,N),term_functor/3)).
term_functor(F, A, N) :-
    '$term_variable'(F),
    '$term_bound'(A),
    '$term_bound'(N),
    N @> 0,
    \+ '$atom'(A), !,
    throw(error(type_error(atom,A),term_functor/3)).
term_functor(F, A, N) :-
    '$term_functor'(F, A, N).

% term_variables(_, Vs) :-
%     '$term_bound'(Vs),
%     '$skip_max_list'(_, _, Vs, Xs),
%     '$term_bound'(Xs),
%     Xs @\= [], !,
%     throw(error(type_error(list,Vs),term_variales/2)).
term_variables(T, Vs) :-
    '$term_variables'(T, Vs).

% subsumes_term/2
'$term_specific'(General, Specific) :-
    '$term_variables'(Specific, SVs0),
    General = Specific,
    '$term_variables'(SVs0, SVs1),
    SVs0 == SVs1.

term_specific(General, Specific) :-
   \+ \+ (
        % term_variables(Specific, SVs0),
        % General = Specific,
        % term_variables(SVs0, SVs1),
        % SVs0 == SVs1
        '$term_specific'(General, Specific)
   ).

term_child(T0, T) :-
    '$term_child'([], T0, T).

'$term_child'(Ts0, T0, T) :-
    '$list_element'(Ts0, T1), T1 == T0, !,
    false.
'$term_child'(Ts0, T, T).
'$term_child'(Ts0, T0, T) :-
    '$term_bound'(T0),
    '$term_univ'(T0, [_|Ts]),
    '$list_element'(Ts, T1),
    '$term_child'([T0|Ts0], T1, T).

% Proper descendants.
term_descendants(T, Ts) :-
    '$term_descendants'(T, Ts).
