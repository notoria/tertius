/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Integer.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% integer_between(A, B, N) :-
%     '$list_element'([A,B,N], T),
%     '$nonvariable'(T),
%     \+ '$integer'(T), !,
%     throw(error(type_error(integer,T),integer_between/3)).
% integer_between(A, B, _N) :-
%     '$list_element'([A,B], T),
%     '$variable'(T), !,
%     throw(error(instantiation_error,integer_between/3)).
integer_between(A, B, N) :-
    '$nonvariable'(N), !,
    A @=< B,
    A @=< N,
    N @=< B.
integer_between(A, B, N) :-
    A @< B,
    '$integer_between'(A, B, N).
integer_between(A, B, B) :-
    A @=< B.

% '$integer_between'(A, A, N) :-
%     !,
%     N = A.
'$integer_between'(A, _, A).
'$integer_between'(A0, B, N) :-
    '$integer_add'(1, A0, A),
    A @< B,
    '$integer_between'(A, B, N).

% range(A, B, N) :-
%     '$list_element'([A,B,N], T),
%     '$nonvariable'(T),
%     \+ '$integer'(T), !,
%     throw(error(type_error(integer,T),range/3)).
% range(A, B, _N) :-
%     '$list_element'([A,B], T),
%     '$variable'(T), !,
%     throw(error(instantiation_error,range/3)).
% range(A, B, N) :-
%     '$nonvariable'(N), !,
%     A @< B,
%     A @=< N,
%     N @< B.
% range(A, B, N) :-
%     A @< B,
%     '$range'(A, B, N).
% 
% '$range'(A, _, A).
% '$range'(A0, B, N) :-
%     '$integer_add'(1, A0, A),
%     A @< B,
%     '$range'(A, B, N).

% succ(S0, S) :-
%     '$variable'(S0),
%     '$variable'(S), !,
%     throw(error(instantiation_error,succ/2)).
% succ(S0, S) :-
%     '$list_element'([S0,S], T),
%     '$nonvariable'(T),
%     \+ '$integer'(T), !,
%     throw(error(type_error(integer,T),succ/2)).
% succ(S0, S) :-
%     '$list_element'([S0,S], T),
%     '$nonvariable'(T),
%     T @< 0, !,
%     throw(error(domain_error(not_less_than_zero,T), succ/2)).
succ(S0, S) :-
    '$integer_add'(S0, 1, S),
    S0 @>= 0.
