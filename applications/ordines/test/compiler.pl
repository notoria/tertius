:- library("list").
:- library("format").

bindings([]).
bindings([A|As]) :-
    list_split(As, Bs, Cs),
    % list_map(dif(A), Bs),
    list_map(=(A), Cs),
    bindings(Bs).

'@@builder'([], _).
'@@builder'([V|Vs], T) :-
    list_element([V|Vs], T).

'@builder'(=, 0, _Fs, _T).
'@builder'(<, S0, Fs, T) :-
    '$unique_variables'(T, Vs),
    list_element(Fs, F),
    term_functor(T0, F),
    '@@builder'(Vs, T0),
    '$integer_add'(1, S, S0),
    term_compare(O, 0, S),
    '@builder'(O, S, Fs, T).

builder(S, Fs, T) :-
    term_compare(O, 0, S),
    '@builder'(O, S, Fs, T).

maker(PI0, PI1, Fs, S, [(T0:-T1),(T2:-true)]) :-
    term_functor(T0, PI0), builder(S, Fs, T0), '$unique_variables'(T0, Vs0), bindings(Vs0),
    term_functor(T1, PI1), builder(S, Fs, T1), '$unique_variables'(T1, Vs1), bindings(Vs1),
    term_functor(T2, PI1), builder(S, Fs, T2), '$unique_variables'(T2, Vs2), bindings(Vs2),
    \+ \+ T1 = T2,
    true.

test :-
    Fs = ['.'/0,'.'/1,'.'/2],
    integer_between(1, 1, A),
    integer_between(0, 2, S),
    % portray_clause(user_error, S),
    maker('$execute'/0, '$predicate'/A, Fs, S, Ps),
    % portray_clause(user_error, Ps),
    list_map(list_map(portray_clause(user_output)), [Ps,[(?-'$execute')]]), false,
    '$pdb_remove'(['$execute'/0,'$predicate'/A]),
    '$pdb_compile'(Ps),
    '$execute',
    false.

gen :-
    stream_property(So, alias(user_output)),
    Fs = ['.'/0,','/2,'.'/2],
    % list_map(portray_clause(user_output), [(?-'$op'(1200,xfx,?-)),(?-'$op'(1200,xfx,:-))]),
    integer_between(1, 3, A),
    integer_between(0, 3, S),
    % portray_clause(user_error, S),
    maker('$execute'/0, '$predicate'/A, Fs, S, Ps),
    % portray_clause(user_error, Ps),
    list_map(portray_clause(So), Ps),
    list_map(portray_clause(So), [(?-'$execute','$pdb_remove'(['$execute'/0,'$predicate'/A]))]),
    false.
