/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    if_/3
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'@if'(T, _Then_0, _Else_0) :-
    variable(T), !,
    throw(error(instantiation_error,if_/2)).
'@if'(true, Then_0, _Else_0) :-
    !,
    call(Then_0).
'@if'(false, _Then_0, Else_0) :-
    !,
    call(Else_0).
'@if'(T, _Then_0, _Else_0) :-
    throw(error(type_error(boolean,T),if_/2)).

if_(Test_1, Then_0, Else_0) :-
    call(Test_1, T),
    '@if'(T, Then_0, Else_0).

=(X, Y, T) :-
    X == Y, !,
    T = true.
=(X, Y, T) :-
    X \= Y, !,
    T = false.
=(X, X, true).
=(X, Y, false) :-
    dif(X, Y).

dif(X, Y, T) :-
    X \= Y, !,
    T = true.
dif(X, Y, T) :-
    X == Y, !,
    T = false.
dif(X, Y, true) :-
    dif(X, Y).
dif(Y, Y, false).

','(G0_1, G1_1, T) :-
    if_(G0_1, call(G1_1, T), T = false).

';'(G0_1, G1_1, T) :-
    if_(G0_1, T = true, call(G1_1, T)).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    if_//3
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% if_(G_1, Then__0, Else__0) -->
%     { call(G_1, Truth) },
%     '@if_'(Truth, Then__0, Else__0).
% 
% '@if_'(Truth, Then__0, Else__0) -->
%     { variable(Truth), throw(error(instantiation_error,if_//3)) }.
% '@if_'( true, Then__0, Else__0) -->
%     !,
%     call(Then__0).
% '@if_'(false, Then__0, Else__0) -->
%     !,
%     call(Else__0).
% '@if_'(Truth, Then__0, Else__0) -->
%     { throw(error(domain_error(boolean,Truth),if_//3)) }.
