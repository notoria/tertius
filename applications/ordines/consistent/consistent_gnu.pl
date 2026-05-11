:- set_prolog_flag(double_quotes, chars).

append([], []).
append([Es0|Ess], Es) :-
    append(Es0, Es1, Es),
    append(Ess, Es1).

element(Es, E) :-
    member(E, Es).

chain(G_2, []).
chain(G_2, [E|Es]) :-
    foldl('@link'(G_2), Es, E, _).

'@link'(G_2, S, S0, S) :-
    call(G_2, S0, S).

foldl(G_3, [], S, S).
foldl(G_3, [E|Es], S0, S) :-
    call(G_3, E, S0, S1),
    foldl(G_3, Es, S1, S).

variant(T, U) :-
    subsumes_term(T, U),
    subsumes_term(U, T).

term_to_chars(T, Os, Cs0, Cs) :-
    write_term_to_chars(Cs1, T, Os),
    append(Cs1, Cs, Cs0).

term_from_chars(T, Os, Cs0, Cs) :-
    \+ \+ read_term_from_chars(Cs0, T, Os),
    Cs1 = [_|_],
    append(Cs1, Cs2, Cs0),
    catch(read_term_from_chars(Cs1, T, Os), error(syntax_error(_),_), false), !,
    Cs = Cs2.

:- op(1, xf, a).
:- op(1, yf, b).

:- op(2, xf, c).
:- op(2, yf, d).
% :- op(1, xfy, e).

% one11([a/1,b/1,c/2,d/2,e/2]).

:- op(1, fx, f).
:- op(1, xfx, f).

:- op(1, fx, g).
:- op(1, yfx, g).

:- op(1, fx, h).
:- op(1, xfy, h).

:- op(1, fy, i).
:- op(1, xfx, i).

:- op(1, fy, j).
:- op(1, yfx, j).

:- op(1, fy, k).
:- op(1, xfy, k).

two11([(f)/1,(f)/2,(g)/1,(g)/2,(h)/1,(h)/2,(i)/1,(i)/2,(j)/1,(j)/2,(k)/1,(k)/2,(a)/1,(b)/1,(c)/1,(d)/1]).

:- op(1, fx, l).
:- op(2, xfx, l).

:- op(1, fx, m).
:- op(2, yfx, m).

:- op(1, fx, n).
:- op(2, xfy, n).

:- op(1, fy, o).
:- op(2, xfx, o).

:- op(1, fy, p).
:- op(2, yfx, p).

:- op(1, fy, q).
:- op(2, xfy, q).

two12([(l)/1,(l)/2,(m)/1,(m)/2,(n)/1,(n)/2,(o)/1,(o)/2,(p)/1,(p)/2,(q)/1,(q)/2,(a)/1,(b)/1,(c)/1,(d)/1]).

:- op(2, fx, r).
:- op(1, xfx, r).

:- op(2, fx, s).
:- op(1, yfx, s).

:- op(2, fx, t).
:- op(1, xfy, t).

:- op(2, fy, u).
:- op(1, xfx, u).

:- op(2, fy, v).
:- op(1, yfx, v).

:- op(2, fy, w).
:- op(1, xfy, w).

two21([(r)/1,(r)/2,(s)/1,(s)/2,(t)/1,(t)/2,(u)/1,(u)/2,(v)/1,(v)/2,(w)/1,(w)/2,(a)/1,(b)/1,(c)/1,(d)/1]).

space(T0, Cs0, Cs) :-
    select(' ', Cs0, Cs1),
    catch(term_from_chars(T, [], Cs1, _), error(syntax_error(_),_), false),
    variant(T0, T), !,
    space(T0, Cs1, Cs).
space(_, Cs, Cs).

consistent :-
    element([two11,two12,two21], G_1),
    call(G_1, Fs),
    consistent(Fs, Ts),
    % maplist(portray_term(user_output), Ts), false,
    element(Ts, T0),
    %%
        % term_to_chars(T0, [ignore_ops(false),quoted(true)], Cs0, "."),
        % catch(term_from_chars(T, [], Cs0, []), error(syntax_error(_),_), T= ?(T0)),
        % \+ variant(T0, T),
        % portray_term(user_error, T0-T),
        % term_to_chars(T0-T, [dquote(true)], Cs, ".\n"),
        % maplist(put_char(user_error), Cs),
        % halt(1).
    %%
        term_to_chars(T0, [ignore_ops(false),quoted(true)], Cs0, ".\n"),
        space(T0, Cs0, Cs),
        maplist(put_char(user_output), Cs),
        false.

consistent(Fs0, Ts) :-
    maplist(fterm, Fs0, Ts0),
    % portray_term(user_error, fterm),
    length(Tss, 3),
    copy_term(Ts0, Es),
    chain(tlevel(Es), [[_]|Tss]),
    % portray_term(user_error, tlevel),
    append(Tss, Ts),
    term_variables(Ts, Vs),
    maplist(=(!), Vs).

portray_term(S, T) :-
    term_to_chars(T, [ignore_ops(false),quoted(true)], Cs, ".\n"),
    maplist(put_char(S), Cs),
    flush_output(S).

fterm(N/A, T) :-
    functor(T, N, A).

tlevel(Es, Ts0, Ts) :-
    findall(T, '@tlevel'(Es, Ts0, T), Ts).

'@tlevel'(Es, Ts, T) :-
    element(Ts, T0),
    copy_term(T0, T),
    Vs = [_|_],
    term_variables(T, Vs),
    element(Vs, V), element(Es, V).
    % maplist(element(Es), Vs).
