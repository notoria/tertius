% '@is'(E) :-
%     integer(E), !.
% '@is'(E0+E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0-E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0*E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0/E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0 div E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0 mod E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0//E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0 rem E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0^E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(-E0) :-
%     '@is'(E0).
% '@is'(abs(E0)) :-
%     '@is'(E0).
% '@is'(sign(E0)) :-
%     '@is'(E0).
% '@is'(min(E0,E1)) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(max(E0,E1)) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(gcd(E0,E1)) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(lcm(E0,E1)) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0<<E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0>>E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(xor(E0,E1)) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0\/E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(E0/\E1) :-
%     '@is'(E0),
%     '@is'(E1).
% '@is'(\E0) :-
%     '@is'(E0).
% '@is'(msb(E0)) :-
%     '@is'(E0).
% '@is'(lsb(E0)) :-
%     '@is'(E0).
% '@is'(popcount(E0)) :-
%     '@is'(E0).

% _ is E0 :-
%     \+ ground(E0), !,
%     throw(error(instantiation_error,(is)/2)).
% _ is E0 :-
%     \+ acyclic(E0), !,
%     throw(error(domain_error(term,E0),(is)/2)).
% _ is E0 :-
%     \+ '@is'(E0), !,
%     throw(error(evaluation_error(E0),(is)/2)).
E is E0 :-
    '$integer'(E0), !,
    E = E0.
E is E0+E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_add'(E2, E3, E).
E is E0-E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_add'(E, E3, E2).
E is E0*E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_mul'(E2, E3, E).
E is E0/E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_mul'(E, E3, E2).
E is E0 div E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_ddqr'(floor, E2, E3, E, _).
E is E0 mod E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_ddqr'(floor, E2, E3, _, E).
E is E0//E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_ddqr'(trunc, E2, E3, E, _).
E is E0 rem E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_ddqr'(trunc, E2, E3, _, E).
E is E0^E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_exp'(E2, E3, E).
E is gcd(E0,E1) :- !,
    E2 is E0,
    E3 is E1,
    '$integer_gcd'(E2, E3, E).
E is lcm(E0,E1) :- !,
    E2 is E0,
    E3 is E1,
    '$integer_lcm'(E2, E3, E).
E is min(E0,E1) :- !,
    E2 is E0,
    E3 is E1,
    '$integer_min'(E2, E3, E).
E is max(E0,E1) :- !,
    E2 is E0,
    E3 is E1,
    '$integer_max'(E2, E3, E).
E is E0<<E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_shl'(E3, E2, E).
E is E0>>E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_shr'(E3, E2, E).
E is xor(E0,E1) :- !,
    E2 is E0,
    E3 is E1,
    '$integer_xor'(E2, E3, E).
E is E0/\E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_and'(E2, E3, E).
E is E0\/E1 :- !,
    E2 is E0,
    E3 is E1,
    '$integer_ior'(E2, E3, E).
% E is floor(E0/E1) :- !,
%     E2 is E0,
%     E3 is E1,
%     '$integer_ddqr'(floor, E2, E3, E, _).
% E is ceil(E0/E1) :- !,
%     E2 is E0,
%     E3 is E1,
%     '$integer_ddqr'(ceil, E2, E3, E, _).
% E is floor(log(E0,E1)) :- !,
%     E2 is E0,
%     E3 is E1,
%     '$integer_log'(floor, E2, E3, E).
% E is ceil(log(E0,E1)) :- !,
%     E2 is E0,
%     E3 is E1,
%     '$integer_log'(ceil, E2, E3, E).
% E is floor(E0) :-
%     \+ '$integer'(E0), !,
%     E0 =.. [N|Es0],
%     '$list_map'('@is_mk'(floor), Es0, Es1),
%     E1 =.. [N|Es1],
%     E is E1.
% E is floor(E0) :- !,
%     E is E0.
% E is ceil(E0) :-
%     \+ '$integer'(E0), !,
%     E0 =.. [N|Es0],
%     '$list_map'('@is_mk'(ceil), Es0, Es1),
%     E1 =.. [N|Es1],
%     E is E1.
% E is ceil(E0) :- !,
%     E is E0.
E is -E0 :- !,
    E1 is E0,
    '$integer_add'(E, E1, 0).
E is abs(E0) :- !,
    E1 is E0,
    '$integer_abs'(E1, E).
E is sign(E0) :- !,
    E1 is E0,
    '$integer_sgn'(E1, E).
E is \E0 :- !,
    E1 is E0,
    '$integer_xor'(-1, E1, E).
E is msb(E0) :- !,
    E1 is E0,
    '$integer_msb'(E1, E).
E is lsb(E0) :- !,
    E1 is E0,
    '$integer_lsb'(E1, E).
E is popcount(E0) :- !,
    E1 is E0,
    '$integer_ct1'(E1, E).
_ is E :-
    throw(error(evaluation_error(E),(is)/2)).

% goal_expansion(E is E0, G) :-
%     false.

E0 < E1 :-
    E2 is E0,
    E3 is E1,
    E2 @< E3.

E0 =< E1 :-
    E2 is E0,
    E3 is E1,
    E2 @=< E3.

E0 =:= E1 :-
    E2 is E0,
    E3 is E1,
    E2 = E3.

E0 >= E1 :-
    E2 is E0,
    E3 is E1,
    E2 @>= E3.

E0 > E1 :-
    E2 is E0,
    E3 is E1,
    E2 @> E3.

E0 =\= E1 :-
    E2 is E0,
    E3 is E1,
    E2 \= E3.
