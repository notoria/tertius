:- library("dcg").
:- library("list").
:- library("format").


gen :-
    Fs = ['.'/0,'.'/1,'.'/2],
    fterms(2, Fs, Es),
    puts(2, Es, C),
    % gets(2, Es, C),
    portray_clause(user_output, C),
    false.

% portray_clause(So, T) :-
%     term_to_chars(T, [ops(true),dquote(true)], Cs, ".\n"),
%     '$put_chars'(So, Cs).
%     % list_map(put_char(So), Cs).

gets(N, Es, C) :-
    list_length(As, N),
    T =.. [get|As],
    generate(Es, As),
    C = T.
    % findall(T, generate(Es, As), Cs).

puts(N, Es, C) :-
    list_length(As0, N),
    list_length(As1, N),
    list_append(As0, As1, As),
    H =.. [put|As1],
    T =.. [put|As],
    generate(Es, As0),
    C = (H:-T).
    % findall((H:-T), generate(Es, As0), Cs).
puts(N, Es, C) :-
    list_length(As0, N),
    list_append(As0, As0, As),
    T =.. [put|As],
    C = T.

generate(Es, As) :-
    list_map(pick(Es), As),
    bindings(As).

pick(Ts, T) :-
    list_element(Ts, T0),
    copy(T0, T).

fterms(N, Fs, [_|Ts]) :-
    list_length(Tss, N),
    list_map(fterm, Fs, Es),
    list_chain(tlevel(Es), [[_]|Tss]),
    list_append(Tss, Ts).

swap(G_2, T0, T) :-
    call(G_2, T, T0).

fterm(F, T) :-
    term_functor(T, F).

tlevel(Es, Ts0, Ts) :-
    findall(T, '@tlevel'(Es, Ts0, T), Ts).

'@tlevel'(Es, Ts, T) :-
    list_element(Ts, T0),
    copy(T0, T),
    Vs = [_|_],
    '$unique_variables'(T, Vs),
    list_element(Vs, V), list_element(Es, V).
    % list_map(list_element(Es), Vs).

bindings(T) :-
    '$unique_variables'(T, Vs),
    '@bindings'(Vs).

'@bindings'([]).
'@bindings'([A|As]) :-
    list_split(As, Bs, Cs),
    list_map(=(A), Cs),
    '@bindings'(Bs).
