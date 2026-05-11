:- library("dcg").
:- library("pio").
:- library("list").
:- library("format").

term_child(T0, T) :-
    variable(T0), !,
    T = T0.
term_child(T0, T) :-
    atomic(T0), !,
    T = T0.
term_child(T0, T) :-
    compound(T0),
    T0 =.. [_|Ts],
    list_element(Ts, T1),
    term_child(T1, T).
term_child(T0, T) :-
    compound(T0), !,
    T = T0.

id(E) --> [E].

eager(G__1, [E|Es]) --> call(G__1, E), eager(G__1, Es).
eager(_G__1, []) --> [].

log(So, L, N, T) :-
    '$integer_shr'(L, N, N0),
    '$integer_shl'(L, N0, N),
    portray_clause(So, T),
    '$stream_flush'(So),
    false.
log(So, L, N, T).

start :-
    start(0).

start(Nth0) :-
    '$prolog_flag'(put, occurs_check, false),
    phrase_from_file(eager(id, Cs), [type(text)], "charon.pl"), !,
    term_from_chars(T0, [], Cs, Cs0),
    call_nth(term_child(T0, T), Nth),
    Nth @>= Nth0,
    log(user_error, 10, Nth, Nth),
    '$compile_predicates_from_clauses'([bad(T)]),
    % portray_clause(user_output, T),
    false.
