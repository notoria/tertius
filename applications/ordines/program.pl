:- library("list").
:- library("format").

program(Gs0, Ts0, N, Ls, Cs, P0, P) :-
    list_map(pf_term, Gs0, Gs),
    list_map(pf_term, Ts0, Ts1),
    list_length(Tss, N),
    [Ts1|_] = Tss,
    list_chain(tlevel, Tss),
    list_append([[_]|Tss], Ts),
    list_map(llist, Ls, Cs0),
    call_nth(list_map(list_map(pick(Gs)), Cs0), C0),
    p(C0,inf,inf) @>= P0,
    list_map('$unique_variables', Cs0, Vss),
    call_nth(list_map(list_map(pick(Ts)), Vss), C1),
    p(C0,C1,inf) @>= P0,
    call_nth(list_map(link, Vss), C2),
    p(C0,C1,C2) @>= P0,
    list_map(clause, Cs0, Cs),
    P = p(C0,C1,C2).

tgenerator(Fs0, N, Fs1, Css) :-
    pf_terms(1, Fs0, [_|Gs]),
    pf_terms(N, Fs1, Ts),
    % list_length(Ts, Tn),
    list_map(tgenerate(Ts), Gs, Css).

tgenerate(Ts, G, Cs) :-
    findall(C, '@tgenerate'(Ts, G, C), Cs).

'@tgenerate'(Ts, G, C) :-
    '$unique_variables'(G, Vs0),
    list_map(pick(Ts), Vs0),
    '$unique_variables'(G, Vs1),
    bindings(Vs1),
    catch(findall(G, G, E), error(Error,_), E=error(Error,_)),
    '@@tgenerate'(G, E, C).

'@@tgenerate'(G, [], false-G) :-
    findall(T, '@fgeneral'(G, T), Ts0),
    variants(Ts0),
    '$uniques'(Ts0, [T]),
    variant(G, T).
'@@tgenerate'(G, [T], true(T)-G) :-
    findall(H, '@tgeneral'(G, H), Ts0),
    variants(Ts0),
    '$uniques'(Ts0, [H]),
    variant(G, H).
'@@tgenerate'(G, error(E,_), error(E,_)-G).

generalize(_, _).
generalize(T0, T) :-
    variable(T0), !,
    T = T0.
generalize(T0, T) :-
    atomic(T0), !,
    T = T0.
generalize(T0, T) :-
    compound(T0), !,
    T0 =.. [N|Ts0],
    list_map(generalize, Ts0, Ts),
    T =.. [N|Ts].

fgeneral(T0, Ts) :-
    findall(T, '@fgeneral'(T0, T), Ts0),
    Ts0 = [_|_], !,
    variants(Ts0),
    '$uniques'(Ts0, Ts1),
    once(list_append(Ts2, [T0], Ts1)),
    fgeneral(Ts2, T0, Ts).
fgeneral(T0, []).

fgeneral([], T0, [T0]).
fgeneral([T0|Ts0], _, Ts) :-
    list_map(fgeneral, [T0|Ts0], Tss),
    list_append(Tss, Ts1),
    variants(Ts1),
    '$uniques'(Ts1, Ts).

'@fgeneral'(G0, G) :-
    generalize(G0, G),
    catch(\+G, error(instantiation_error,_), false).

tgeneral(T0, Ts) :-
    findall(T, '@tgeneral'(T0, T), Ts0),
    Ts0 = [_|_], !,
    variants(Ts0),
    '$uniques'(Ts0, Ts1),
    once(list_append(Ts2, [T0], Ts1)),
    tgeneral(Ts2, T0, Ts).
tgeneral(T0, []).

tgeneral([], T0, [T0]).
tgeneral([T0|Ts0], _, Ts) :-
    list_map(tgeneral, [T0|Ts0], Tss),
    list_append(Tss, Ts1),
    variants(Ts1),
    '$uniques'(Ts1, Ts).

'@tgeneral'(G0, G) :-
    generalize(G0, G),
    % catch(\+ \+ G, error(instantiation_error,_), false).
    term_copy(G0, H0),
    call(H0),
    term_copy(G, H),
    catch(H, error(instantiation_error,_), false),
    subsumes(H, H0).

variants([]).
variants([T|Ts]) :-
    list_map('@variant'(T), Ts),
    variants(Ts).

'@variant'(T0, T) :-
    variant(T0, T), !,
    T0 = T.
'@variant'(T0, T).

pf_terms(N, Fs, [_|Ts]) :-
    list_length(Tss, N),
    list_map(pf_term, Fs, Ts0),
    term_copy(Ts0, Es),
    list_chain(tlevel(Es), [[_]|Tss]),
    list_append(Tss, Ts).

pf_term(N/A, T) :-
    term_functor(T, N, A).

tlevel(Es, Ts0, Ts) :-
    findall(T, '@tlevel'(Es, Ts0, T), Ts).

'@tlevel'(Es, Ts, T) :-
    list_element(Ts, T0),
    term_copy(T0, T),
    '$unique_variables'(T, Vs),
    list_element(Vs, V),
    list_element(Es, V).

pick(Ts, T) :-
    list_element(Ts, T0),
    term_copy(T0, T).

llist(En, Es) :-
    list_length(Es, En).

link(T) :-
    '$unique_variables'(T, Vs),
    bindings(Vs).

bindings([]).
bindings([A|As]) :-
    list_split(As, Bs, Cs),
    list_map(=(A), Cs),
    bindings(Bs).

clause([H], H).
clause([H|Gs0], (H:-G)) :-
    list_reversed(Gs0, [G0|Gs]),
    list_foldl(goals_goal(','), Gs, G0, G).

goals_goal(',', G, S, (G,S)).
goals_goal(';', G, S, (G;S)).

output(R-G) :-
    output(R, G).

output(false, G) :-
    portray_clause(user_output, (test(G):-false(G))).
output(true(T), G) :-
    portray_clause(user_output, (test(G):-true(T,G))).
output(error(T,_), G) :-
    portray_clause(user_output, (test(G):-error(error(T,_),G))).

test :-
    false,
    program([add/3], [z/0,s/1], 1, [1,2], Cs, p(0,0,0), P),
    portray_clause(user_output, P-Cs),
    false.
test :-
    false,
    % findall(N/A, (list_element([0,1,2], A), list_element([0,'[',']','][',[],'.','..'], N), term_functor(_, N, A)), Fs),
    Fs = [0/0,[]/0,'.'/0,'..'/0,'.'/1,'.'/2],
    tgenerator([atom_chars/2], 2, Fs, Css),
    list_append(Css, Cs),
    list_map(list_map(output), Css),
    false.
test :-
    false,
    findall(N/A, (list_element([0,1,2], A), list_element([0,1,2,'.'], N), term_functor(_, N, A)), Fs),
    tgenerator([term_functor/3], 1, Fs, Css),
    list_append(Css, Cs),
    list_map(list_map(output), Css),
    false.
test :-
    false,
    % findall(N/A, (list_element([0,1,2], A), list_element([0,[],'.'], N), term_functor(_, N, A)), Fs),
    Fs = [0/0,[]/0,'.'/0,'.'/1,'.'/2],
    tgenerator([(=..)/2], 2, Fs, Css),
    list_append(Css, Cs),
    list_map(list_map(output), Css),
    false.
test :-
    false,
    % findall(N/A, (list_element([0,1,2], A), list_element([0,1,2,[],'.'], N), term_functor(_, N, A)), Fs),
    Fs = [0/0,1/0,2/0,'.'/0,'.'/1,'.'/2],
    tgenerator([term_arg0/3], 1, Fs, Css),
    list_append(Css, Cs),
    list_map(list_map(output), Css),
    false.
test :-
    % false,
    % findall(N/A, (list_element([0,1,2], A), list_element([0,1,2,[],'.'], N), term_functor(_, N, A)), Fs),
    Fs = [0/0,1/0,2/0,'.'/0,'.'/1,'.'/2],
    tgenerator([term_rst0/3], 1, Fs, Css),
    list_append(Css, Cs),
    list_map(list_map(output), Css),
    false.
